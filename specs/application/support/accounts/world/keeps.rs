//! The world of the application's features about accounts and tournaments, in
//! `support/accounts.rs`: what keeps the accounts, the tournaments, the commentaries and the
//! manager notes, as the scenarios ask it, and what the steps of the commentaries and the notes
//! keep.

use std::pin::Pin;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::emails_written::WrittenTo;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentId, Commentary, CommentaryId};
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use serde_json::Value;

use crate::opaque::Opaque;

use super::SeenEmail;

/// What keeps the accounts, as the scenarios ask it: each asking is a request of its own, as a
/// command's would be, and is let go of before the next.
#[async_trait]
pub trait KeepsAccounts: Send + Sync {
    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Implementations may panic where `address` cannot be hashed; the one over Postgres never does
    /// in practice, as an HMAC takes a key of any length.
    fn hash(&self, address: &EmailAddress) -> String;

    /// Appends `events` to the account's stream, which is expected to be at `expected`, as a
    /// command would, so that what finds accounts by their address and their Google account is told
    /// of them.
    async fn append(&self, id: &AccountId, expected: u64, events: &[Event]) -> Result<(), Failure>;

    /// The account, as a command would load it.
    async fn read_back(&self, id: &AccountId) -> Result<Account, Failure>;

    /// The account found at `address`, in any case.
    ///
    /// # Panics
    ///
    /// Implementations may panic where looking for the account fails.
    async fn find(&self, address: &EmailAddress) -> Option<AccountId>;

    /// How many accounts are found at `address`, which is one at most where nothing has gone wrong.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn accounts_at(&self, address: &EmailAddress) -> usize;

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading the queue fails.
    async fn emails(&self) -> Vec<SeenEmail>;

    /// The name and what was kept of each of the account's events, in the order they were kept, as
    /// they are kept: what is personal is sealed.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn kept_events(&self, id: &AccountId) -> Vec<(String, Value)>;

    /// Counts an email of `kind` as written to `to` at `at`, as sending it would have.
    ///
    /// # Panics
    ///
    /// Implementations may panic where recording it fails.
    async fn record_written(&self, to: &WrittenTo, kind: &str, at: ReadOnlyDate);

    /// Whom every email counted as written was written to, as each is kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn written_to(&self) -> Vec<String>;

    /// How many passwords have been checked, against a hash or against none.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the application's password hasher has not been stood up yet.
    fn passwords_checked(&self) -> usize;

    /// What an account brought over by the import with `password` is kept with: an imported
    /// hash of it, imported as the site imports one.
    ///
    /// # Panics
    ///
    /// Implementations may panic where importing the hash fails.
    async fn brought_over_with(&self, password: &str) -> String;

    /// Whether `hash` is still an imported one, not yet made again.
    fn is_imported(&self, hash: &str) -> bool;

    /// Takes every kept event away, as nothing on the site does, so that a scenario can show what
    /// is answered without them: what the read models keep, and nothing the events would say.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the events cannot be reached or does not take the
    /// statement.
    async fn lose_the_events(&self);

    /// Keeps an entry in the server's log as the logger would have written it, `at` the moment it
    /// says it was written, and what it carried besides what it said where the scenario says.
    /// Answers the entry's id, the name it is read back by.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the log cannot be reached or does not keep the
    /// entry.
    async fn keep_log_line(
        &self,
        at: ReadOnlyDate,
        message: &str,
        severity: Option<&str>,
        reference: Option<&str>,
    ) -> String;

    /// Has the server's log refuse to be read, as a journal that is not there does.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the log cannot be reached.
    async fn make_the_log_unreadable(&self);
}

/// What keeps the tournaments, beside the accounts, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsTournaments: Send + Sync {
    /// The tournament, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a tournament.
    async fn tournament(&self, id: &TournamentId) -> Option<Tournament>;

    /// Every event kept of the tournament, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn tournament_events(&self, id: &TournamentId) -> Vec<Event>;

    /// How many tournaments are kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the tournaments cannot be reached or does not
    /// take the query.
    async fn tournaments_kept(&self) -> usize;

    /// Every event kept in `stream`, in the order it was kept: a competition's, as well as a
    /// tournament's.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn stream_events(&self, stream: &str) -> Vec<Event>;

    /// The streams of every anonymising kept, in the order they were first kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the tournaments cannot be reached or does not
    /// take the query.
    async fn anonymisings_kept(&self) -> Vec<String>;

    /// Appends `events` to `stream`, which is at `expected`, through the projecting store in a
    /// request of its own, as a command would, so that the read models are told.
    ///
    /// # Panics
    ///
    /// Implementations may panic where appending fails, as it does where `stream` is not at
    /// `expected`.
    async fn append(&self, stream: &str, expected: u64, events: &[Event]);

    /// Carries out `asking`, and says how many questions it asked of whatever keeps the
    /// tournaments.
    ///
    /// # Panics
    ///
    /// Implementations may panic where `asking` does.
    async fn questions_asked_by<'a>(
        &self,
        asking: Pin<Box<dyn Future<Output = ()> + Send + 'a>>,
    ) -> usize;
}

/// What keeps the commentaries, and what finds them, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsCommentaries: Send + Sync {
    /// The tournament's commentaries as its read model lists them, the most recently started first.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading them fails.
    async fn commentaries_of(
        &self,
        tournament: &TournamentId,
    ) -> Vec<croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::CommentaryListed>;

    /// The commentary, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a commentary.
    async fn commentary(&self, id: &CommentaryId) -> Option<Commentary>;

    /// Every event kept of the commentary, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn commentary_events(&self, id: &CommentaryId) -> Vec<Event>;
}

/// Commentaries', in `support/commentaries/commentaries.rs` and beside it.
#[derive(Debug, Default)]
pub struct Commentaries {
    /// What keeps them.
    pub keeping: Option<Opaque<Arc<dyn KeepsCommentaries>>>,
    /// What the last starting answered.
    pub started: Option<CommentaryId>,
    // What the last adding of a comment answered, and every comment the scenario has had added, by
    // what it said, so that one edited or deleted is still found by what it said.
    pub commented: Option<CommentId>,
    pub comments: Vec<(String, CommentId)>,
    /// The startings waiting to be sent at once.
    pub starting:
        Vec<croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentary>,
    /// The changings of titles waiting to be sent at once, with them.
    pub changing: Vec<croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::ChangeCommentaryTitle>,
    /// Waited at, once, by each of two requests sent at once, just after each has read what it
    /// decides by: set while they are sent and nowhere else, so that the two are underway at the
    /// same moment and not one done before the other begins.
    pub holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

/// What keeps the manager notes, and what lists them, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsManagerNotes: Send + Sync {
    /// The tournament's notes as its read model lists them, the most recently written first.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading them fails.
    async fn manager_notes_of(
        &self,
        tournament: &TournamentId,
    ) -> Vec<croquetscores_application::operations::tournaments::its_notes::manager_note_operations::ManagerNoteHeading>;

    /// The note, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a manager note.
    async fn manager_note(&self, id: &ManagerNoteId) -> Option<ManagerNote>;

    /// Every event kept of the note, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn manager_note_events(&self, id: &ManagerNoteId) -> Vec<Event>;
}

/// Manager notes', in `support/tournaments/its_notes/manager_notes.rs` and beside it.
#[derive(Debug, Default)]
pub struct ManagerNotes {
    /// What keeps them.
    pub keeping: Option<Opaque<Arc<dyn KeepsManagerNotes>>>,
    /// What the next adding or editing of a note says beneath its title, which is nothing until the
    /// scenario says.
    pub saying: String,
    /// What the last adding answered.
    pub added: Option<ManagerNoteId>,
    /// What the last asking for a note to edit answered.
    pub to_edit: Option<
        croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteAsItIs,
    >,
    /// What the last listing of a tournament's notes answered.
    pub listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::its_notes::manager_note_operations::ManagerNoteHeading,
        >,
    >,
    /// Every note the scenario has had added, by the title it was added with, so that one deleted,
    /// which the list no longer has, is still found.
    pub known: Vec<(String, ManagerNoteId)>,
    /// The addings waiting to be sent at once.
    pub adding:
        Vec<croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNote>,
    /// Waited at, once, by each of two requests sent at once, just after each has read what it
    /// decides by: set while they are sent and nowhere else, so that the two are underway at the
    /// same moment and not one done before the other begins.
    pub holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}
