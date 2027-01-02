//! What stands behind the application's features about accounts and tournaments, in
//! `support/postgres/postgres_accounts.rs`: the accounts, tournaments, commentaries and manager
//! notes kept in Postgres, as the scenarios ask them.

use crate::accounts::{
    KeepsAccounts, KeepsCommentaries, KeepsManagerNotes, KeepsTournaments, SeenEmail,
};
use crate::imported_passwords::old_hash_of;
use crate::questions;
use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::its_notes::manager_note_operations::{
    ManagerNoteHeading, TournamentManagerNotes,
};
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::{
    CommentaryListed, TournamentCommentaries,
};
use croquetscores_application::ports::email::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_infrastructure::passwords::imported_hasher::IMPORTED;
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

use super::{PostgresAccounts, stand_in_journal};

#[async_trait]
impl KeepsAccounts for PostgresAccounts {
    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length, as `KeyedEmailAddressHasher::hash`
    /// says.
    fn hash(&self, address: &EmailAddress) -> String {
        self.kept.hash(address)
    }

    /// Appends `events` to the account's stream, which is expected to be at `expected`, as a
    /// command would.
    async fn append(&self, id: &AccountId, expected: u64, events: &[Event]) -> Result<(), Failure> {
        self.kept.append(id, expected, events).await
    }

    /// The account, as a command would load it.
    async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        self.kept.read_back(id).await
    }

    /// The account found at `address`, in any case.
    ///
    /// # Panics
    ///
    /// Where looking for the account fails.
    async fn find(&self, address: &EmailAddress) -> Option<AccountId> {
        let by_address = Arc::clone(&self.kept.by_address);
        self.kept
            .request(|| async { by_address.find(address).await })
            .await
            .expect("looked")
    }

    /// How many accounts are found at `address`, which is one at most where nothing has gone wrong.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn accounts_at(&self, address: &EmailAddress) -> usize {
        let accounts: i64 = sqlx::query_scalar(
            "select count(*) from accounts_by_email_address where email_address_hash = $1",
        )
        .bind(self.kept.hash(address))
        .fetch_one(&mut self.kept.database.connect().await)
        .await
        .expect("counted");
        usize::try_from(accounts).expect("a count")
    }

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Where reading the queue fails.
    async fn emails(&self) -> Vec<SeenEmail> {
        self.kept
            .emails()
            .await
            .into_iter()
            .map(|email| SeenEmail {
                kind: email.kind,
                language: email.language,
                to: email.to,
                website: email.website,
                link: email.link,
                link_works_until: email.link_works_until,
                reply_to: email.reply_to,
                given_up: email.given_up,
                fill: email.fill.unwrap_or_default(),
            })
            .collect()
    }

    /// The name and what was kept of each of the account's events, in the order they were kept, as
    /// they are kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn kept_events(&self, id: &AccountId) -> Vec<(String, Value)> {
        self.kept
            .events_of(id)
            .await
            .into_iter()
            .map(|(_, name, data)| (name, data))
            .collect()
    }

    /// Counts an email of `kind` as written to `to` at `at`, as sending it would have.
    ///
    /// # Panics
    ///
    /// Where recording it fails.
    async fn record_written(&self, to: &WrittenTo, kind: &str, at: ReadOnlyDate) {
        let written = self.written();
        self.kept
            .request(|| async { written.record(to, kind, at).await })
            .await
            .expect("recorded");
    }

    /// Whom every email counted as written was written to, as each is kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn written_to(&self) -> Vec<String> {
        self.kept
            .rows("select written_to from emails_written")
            .await
    }

    /// How many passwords have been checked, against a hash or against none.
    ///
    /// # Panics
    ///
    /// Where the application's password hasher has not been stood up yet.
    fn passwords_checked(&self) -> usize {
        self.signing_in().argon2.asked()
    }

    /// What an account brought over by the import with `password` is kept with: an imported
    /// hash of it, imported as the site imports one.
    ///
    /// # Panics
    ///
    /// Where importing the hash fails.
    async fn brought_over_with(&self, password: &str) -> String {
        self.hasher()
            .await
            .import(&old_hash_of(password))
            .await
            .expect("imported")
    }

    fn is_imported(&self, hash: &str) -> bool {
        hash.starts_with(IMPORTED)
    }

    /// Has the journal hold an entry as the logger wrote it and the journal took it, at the moment
    /// the line says it was written.
    ///
    /// # Panics
    ///
    /// Where the journal cannot be made or written.
    async fn keep_log_line(
        &self,
        at: ReadOnlyDate,
        message: &str,
        severity: Option<&str>,
        reference: Option<&str>,
    ) -> String {
        let journal = self.journal();
        let line = stand_in_journal::site_line(Some(at), message, severity, reference);
        let entry = journal.entry(&line, at, None);
        journal.hold(std::slice::from_ref(&entry));
        entry["__CURSOR"]
            .as_str()
            .expect("An entry the journal holds is named.")
            .to_owned()
    }

    /// Takes the journal away, so that the log cannot be read.
    ///
    /// # Panics
    ///
    /// Where the journal cannot be made or taken away.
    async fn make_the_log_unreadable(&self) {
        self.journal().take_away();
    }

    /// Takes every kept event away, as nothing on the site does.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the statement.
    async fn lose_the_events(&self) {
        sqlx::raw_sql("delete from events")
            .execute(&mut self.kept.database.connect().await)
            .await
            .expect("the events gone");
    }
}

#[async_trait]
impl KeepsTournaments for PostgresAccounts {
    /// The tournament, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a tournament. Otherwise never in practice:
    /// only where `Tournament::from_stream` does, and it says why it does not.
    async fn tournament(&self, id: &TournamentId) -> Option<Tournament> {
        let events = self.tournament_events(id).await;
        (!events.is_empty())
            .then(|| Tournament::from_stream(id.clone(), &events).expect("a tournament"))
    }

    /// Every event kept of the tournament, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn tournament_events(&self, id: &TournamentId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }

    /// How many tournaments are kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn tournaments_kept(&self) -> usize {
        let kept: i64 = sqlx::query_scalar(
            "select count(distinct stream_id) from events where stream_id like 'tournament/%'",
        )
        .fetch_one(&mut self.kept.database.connect().await)
        .await
        .expect("counted");
        usize::try_from(kept).expect("a count")
    }

    /// Every event kept in `stream`, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn stream_events(&self, stream: &str) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(stream).await })
            .await
            .expect("its events")
    }

    /// The streams of every anonymising kept, in the order they were first kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn anonymisings_kept(&self) -> Vec<String> {
        sqlx::query_scalar(
            "select stream_id from events where stream_id like 'anonymising/%'
              group by stream_id order by min(id)",
        )
        .fetch_all(&mut self.kept.database.connect().await)
        .await
        .expect("listed")
    }

    /// Appends `events` to `stream`, which is at `expected`, through the projecting store in a
    /// request of its own.
    ///
    /// # Panics
    ///
    /// Where appending fails.
    async fn append(&self, stream: &str, expected: u64, events: &[Event]) {
        let projecting = self.projecting();
        self.kept
            .request(|| async { projecting.append_events(stream, expected, events).await })
            .await
            .expect("appended");
    }

    /// Carries out `asking`, and says how many questions it asked of the database.
    ///
    /// # Panics
    ///
    /// Where `asking` does.
    async fn questions_asked_by<'a>(
        &self,
        asking: Pin<Box<dyn Future<Output = ()> + Send + 'a>>,
    ) -> usize {
        let ((), asked) = questions::counted(asking).await;
        asked
    }
}

#[async_trait]
impl KeepsCommentaries for PostgresAccounts {
    /// The tournament's commentaries as its read model lists them, the most recently started first.
    ///
    /// # Panics
    ///
    /// Where reading them fails.
    async fn commentaries_of(&self, tournament: &TournamentId) -> Vec<CommentaryListed> {
        let commentaries = Arc::clone(&self.kept.commentaries);
        self.kept
            .request(|| async { commentaries.listed(tournament).await })
            .await
            .expect("its commentaries")
    }

    /// The commentary, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a commentary. Otherwise never in practice:
    /// only where `Commentary::from_stream` does, and it says why it does not.
    async fn commentary(&self, id: &CommentaryId) -> Option<Commentary> {
        let events = self.commentary_events(id).await;
        (!events.is_empty())
            .then(|| Commentary::from_stream(id.clone(), &events).expect("a commentary"))
    }

    /// Every event kept of the commentary, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn commentary_events(&self, id: &CommentaryId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }
}

#[async_trait]
impl KeepsManagerNotes for PostgresAccounts {
    /// The tournament's notes as its read model lists them, the most recently written first.
    ///
    /// # Panics
    ///
    /// Where reading them fails.
    async fn manager_notes_of(&self, tournament: &TournamentId) -> Vec<ManagerNoteHeading> {
        let notes = Arc::clone(&self.kept.manager_notes);
        self.kept
            .request(|| async { notes.of(tournament).await })
            .await
            .expect("its manager notes")
    }

    /// The note, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a manager note. Otherwise never in practice:
    /// only where `ManagerNote::from_stream` does, and it says why it does not.
    async fn manager_note(&self, id: &ManagerNoteId) -> Option<ManagerNote> {
        let events = self.manager_note_events(id).await;
        (!events.is_empty())
            .then(|| ManagerNote::from_stream(id.clone(), &events).expect("a manager note"))
    }

    /// Every event kept of the note, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn manager_note_events(&self, id: &ManagerNoteId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }
}
