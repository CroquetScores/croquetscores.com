//! What stands behind the application's features about accounts and tournaments: the accounts and
//! tournaments kept in Postgres, on a database of the scenario's own
//! (`infrastructure/support/kept_accounts.rs`), and each part of the application, stood up over
//! them as the site stands it up, with what the scenarios ask of it put around what it is given.
//! The world and the steps are the application's (`specs/application/support/accounts.rs` and
//! those beside it), which ask what keeps the accounts through `KeepsAccounts` and send what they
//! ask through the mediator put together here. Included by the steps of every feature of the
//! application about accounts.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::accounts::account_profile::AccountProfileHandler;
use croquetscores_application::operations::accounts::accounts_with_role::AccountsWithRoleHandler;
use croquetscores_application::operations::accounts::add_role::{AddRoleHandler, AddRoleValidator};
use croquetscores_application::operations::accounts::api_keys_of_account::ApiKeysOfAccountHandler;
use croquetscores_application::operations::accounts::api_keys_of_every_account::ApiKeysOfEveryAccountHandler;
use croquetscores_application::operations::accounts::ask_to_change_email_address::{
    AskToChangeEmailAddressHandler, AskToChangeEmailAddressValidator, AskingToMoveWith,
};
use croquetscores_application::operations::accounts::ask_to_forget_account::AskToForgetAccountHandler;
use croquetscores_application::operations::accounts::ask_to_set_password::{
    AskToSetPasswordHandler, AskingToSetPasswordWith,
};
use croquetscores_application::operations::accounts::change_api_key_limits::{
    ChangeApiKeyLimitsHandler, ChangeApiKeyLimitsValidator,
};
use croquetscores_application::operations::accounts::change_email_address::{
    ChangeEmailAddressHandler, MovingWith,
};
use croquetscores_application::operations::accounts::change_name::{
    ChangeNameHandler, ChangeNameValidator,
};
use croquetscores_application::operations::accounts::change_password::{
    ChangePasswordHandler, ChangePasswordValidator, ChangingWith,
};
use croquetscores_application::operations::accounts::confirm_email_address::{
    ConfirmEmailAddressHandler, ConfirmEmailAddressValidator, ConfirmingWith,
};
use croquetscores_application::operations::accounts::create_api_key::{
    CreateApiKeyHandler, CreateApiKeyValidator,
};
use croquetscores_application::operations::accounts::forget_account::ForgetAccountHandler;
use croquetscores_application::operations::accounts::identify_api_key::IdentifyApiKeyHandler;
use croquetscores_application::operations::accounts::register_account::{
    RegisterAccountHandler, RegisterAccountValidator, RegisteringWith,
};
use croquetscores_application::operations::accounts::remove_role::RemoveRoleHandler;
use croquetscores_application::operations::accounts::report_unreachable_service::ReportUnreachableServiceHandler;
use croquetscores_application::operations::accounts::reset_password::{
    ResetPasswordHandler, ResetPasswordValidator, ResettingWith,
};
use croquetscores_application::operations::accounts::revoke_api_key::{
    RevokeApiKeyHandler, RevokeApiKeyValidator,
};
use croquetscores_application::operations::accounts::send_confirmation_link_again::{
    SendConfirmationLinkAgainHandler, SendingAgainWith,
};
use croquetscores_application::operations::accounts::set_new_password::{
    SetNewPasswordHandler, SetNewPasswordValidator, SettingWith,
};
use croquetscores_application::operations::accounts::sign_in::SignInHandler;
use croquetscores_application::operations::accounts::sign_in_with_google::{
    SignInWithGoogleHandler, SigningInWithGoogleWith,
};
use croquetscores_application::operations::accounts::signed_in_account::SignedInAccountHandler;
use croquetscores_application::operations::accounts::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_forgetting_link_is_worth::WhatAForgettingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_moving_link_is_worth::WhatAMovingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorthHandler;
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccessHandler;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgainHandler;
use croquetscores_application::operations::logs::log_entries::LogEntriesHandler;
use croquetscores_application::operations::tournaments::manager_note_operations::{
    ManagerNoteHeading, TournamentManagerNotes,
};
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentaryListed, TournamentCommentaries,
};
use croquetscores_application::operations::tournaments::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::update_tournament::UpdateTournamentHandler;
use croquetscores_application::operations::tournaments::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDoInTournamentHandler, WhatAReaderMayDoInTournamentHandler,
};
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountriesHandler;
use croquetscores_application::ports::email_address_hasher::EmailAddressHasher;
use croquetscores_application::ports::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::ports::event_store::EventStore;
use croquetscores_application::ports::games::{Games, GamesKeptByCompetitions};
use croquetscores_application::ports::password_hasher::PasswordHasher;
use croquetscores_application::ports::transactions::Transactions;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::anonymisings::anonymising::{
    Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId, CommentaryState};
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::keys::signed_links::SignedLinks;
use croquetscores_infrastructure::logs::journal_server_log::JournalServerLog;
use croquetscores_infrastructure::passwords::argon2_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::passwords::argon2id::Argon2id;
use croquetscores_infrastructure::passwords::imported_hasher::{IMPORTED, ImportedPasswordHasher};
use croquetscores_infrastructure::passwords::sha1_hasher::Sha1PasswordHasher;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres::handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use cucumber::given;
use serde_json::Value;

use crate::accounts::{
    Accounts, KeepsAccounts, KeepsCommentaries, KeepsManagerNotes, KeepsTournaments, SeenEmail,
};
use crate::database::ScenarioDatabase;
use crate::imported_passwords::{SCENARIOS_SITE_SALT, old_hash_of};
use crate::kept_accounts::{KeptAccounts, Store, a_key};
use crate::opaque::Opaque;

#[path = "postgres_accounts/games_in_a_request.rs"]
mod games_in_a_request;
#[path = "postgres_accounts/tournament_parts.rs"]
mod tournament_parts;
#[path = "postgres_accounts/wrapped.rs"]
mod wrapped;

use games_in_a_request::GamesInARequest;
use tournament_parts::{
    TournamentParts, register_competition_entries, register_competition_pages,
    register_competition_validators, register_games, register_notes_and_commentaries,
    register_public_competitions, register_public_rankings_and_moves, register_roles_and_events,
    register_scorers_and_representing, register_tournament_lists, register_tournament_parts,
    register_tournament_validators, register_website_lists,
};
use wrapped::{
    HeldAtOnce, Interrupting, NotesHeldAtOnce, Paired, Refusing, WatchedAddress, WatchedGoogle,
};

// The server's log is a journal of the scenario's own, which the entries are put in the same way
// for every feature that holds them, so it is one file, found here beside the rest of what keeps
// accounts.
#[path = "stand_in_journal.rs"]
mod stand_in_journal;

// The players the world rankings know are kept on the same database, and the import is stood up
// over them in the mediator the accounts stand up.
#[path = "postgres_world_rankings.rs"]
mod postgres_world_rankings;

/// What signing in checks and hashes its passwords with: the application's hasher, which checks
/// today's hashes and imported ones, and the argon2 it checks with, which counts every check, real
/// ones and those against no hash alike.
struct SigningIn {
    argon2: Arc<Argon2id>,
    hasher: Arc<ImportedPasswordHasher>,
}

/// What keeps the accounts, and the password hasher, made the first time anything stood up asks for
/// it, so that everything stood up beside it checks and hashes alike.
pub struct PostgresAccounts {
    kept: KeptAccounts,
    signing_in: tokio::sync::OnceCell<SigningIn>,
    /// The server's log, made the first time a scenario holds an entry in it or reads it, since
    /// few of the scenarios over this world do.
    journal: std::sync::OnceLock<stand_in_journal::StandInJournal>,
}

impl PostgresAccounts {
    /// The scenario's journal of the server's log.
    fn journal(&self) -> &stand_in_journal::StandInJournal {
        self.journal
            .get_or_init(stand_in_journal::StandInJournal::create)
    }

    /// The scenario's database, to be dropped once the scenario is over.
    pub fn database(&self) -> ScenarioDatabase {
        self.kept.database.clone()
    }

    /// What signing in checks and hashes its passwords with.
    ///
    /// # Panics
    ///
    /// Where the application's password hasher has not been stood up yet.
    fn signing_in(&self) -> &SigningIn {
        self.signing_in
            .get()
            .expect("The application's password hasher has not been stood up.")
    }

    /// The application's password hasher, made the first time anything asks for it.
    ///
    /// # Panics
    ///
    /// Where Argon2 or its hashing thread fails while the hasher is made ready. The scenarios' salt
    /// for the imported hashes is always one it takes.
    async fn hasher(&self) -> Arc<ImportedPasswordHasher> {
        let signing_in = self
            .signing_in
            .get_or_init(|| async {
                let argon2 = Arc::new(Argon2id::default());
                let sha1 =
                    Arc::new(Sha1PasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt"));
                let hasher = Arc::new(ImportedPasswordHasher::new(Arc::clone(&argon2), Some(sha1)));
                hasher.prepare().await.expect("prepared");
                SigningIn { argon2, hasher }
            })
            .await;
        Arc::clone(&signing_in.hasher)
    }

    fn accounts<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<AccountState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn tournaments<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<TournamentState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: TournamentId, events: &[Event]| {
                Tournament::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn competitions<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<CompetitionState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: CompetitionId, events: &[Event]| {
                AggregateRoot::rebuilt_from(id, CompetitionState::default(), events)
                    .map_err(|failure| failure.code().into())
            },
        ))
    }

    fn commentaries<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<CommentaryState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: CommentaryId, events: &[Event]| {
                Commentary::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn manager_notes<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<ManagerNoteState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: ManagerNoteId, events: &[Event]| {
                ManagerNote::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn anonymisings<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<AnonymisingState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: AnonymisingId, events: &[Event]| {
                Anonymising::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn projecting(&self) -> Arc<ProjectingEventStore<Store>> {
        Arc::clone(&self.kept.keeping.projecting)
    }

    fn handled(&self) -> Arc<PostgresHandledRequests> {
        Arc::new(PostgresHandledRequests::new(Arc::clone(
            &self.kept.unit_of_work,
        )))
    }

    fn written(&self) -> Arc<PostgresEmailsWritten> {
        Arc::new(PostgresEmailsWritten::new(Arc::clone(
            &self.kept.unit_of_work,
        )))
    }

    fn addresses(&self) -> Arc<dyn EmailAddressHasher> {
        Arc::clone(&self.kept.hasher) as Arc<dyn EmailAddressHasher>
    }
}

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

/// What keeps the scenario's accounts, made the first time anything stood up asks, with the site's
/// links beside it, so that what one part makes and another reads are signed with the one key.
///
/// # Panics
///
/// Where something other than what keeps accounts in Postgres was stood up behind the world, or the
/// scenario's database cannot be made or reached, as `KeptAccounts::stand_up` says.
async fn stood_up(world: &mut Accounts) -> Arc<PostgresAccounts> {
    if world.keeping.is_none() {
        let kept = KeptAccounts::stand_up(Arc::default(), Arc::default()).await;
        let postgres = Arc::new(PostgresAccounts {
            kept,
            signing_in: tokio::sync::OnceCell::new(),
            journal: std::sync::OnceLock::new(),
        });
        world.keeping = Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsAccounts>));
        world.tournaments.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsTournaments>));
        world.commentaries.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsCommentaries>));
        world.manager_notes.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsManagerNotes>));
        world.links = Some(Opaque(Arc::new(SignedLinks::new(&a_key()))));
        world.behind.put(Arc::clone(&postgres));
    }
    Arc::clone(world.behind.get::<Arc<PostgresAccounts>>())
}

/// The application's password hasher, made the first time anything stood up asks for it.
///
/// # Panics
///
/// As `stood_up` does: where something else was stood up behind the world, or the scenario's
/// database cannot be made or reached.
async fn the_application_hasher(world: &mut Accounts) -> Arc<ImportedPasswordHasher> {
    let hasher = stood_up(world).await.hasher().await;
    if world.passwords.is_none() {
        world.passwords = Some(Opaque(Arc::clone(&hasher) as Arc<dyn PasswordHasher>));
    }
    hasher
}

/// The validation standing in front of the mediator, which `what` is registered with.
///
/// # Panics
///
/// Where nothing stands in front of `what` to validate it.
fn validation(world: &Accounts, what: &str) -> ValidationBehaviour {
    world
        .validation
        .clone()
        .unwrap_or_else(|| panic!("Nothing stands in front of {what} to validate it."))
}

/// The mediator `what` is sent through.
///
/// # Panics
///
/// Where nothing stands in front of `what` to send it.
fn mediator<'a>(world: &'a mut Accounts, what: &str) -> &'a mut Mediator {
    world
        .mediator
        .as_mut()
        .unwrap_or_else(|| panic!("Nothing stands in front of {what} to send it."))
}

/// A mediator validating each command first, so that one breaking a rule is refused before a
/// transaction is opened for it, and running it in a transaction then.
fn a_mediator<'a>(world: &'a mut Accounts, postgres: &PostgresAccounts) -> &'a mut Mediator {
    let validation = ValidationBehaviour::default();
    world.validation = Some(validation.clone());
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    world.mediator.insert(mediator)
}

// Standing each part up ----------------------------------------------------------------------------

// Registering, asking for a way back in and asking to set a password each stand up the mediator
// when nothing has yet, and are put in the one already there when something has, so that a
// scenario can send a request of one kind carrying the id another kind claimed.

/// Stands up the application's registering, in the mediator already there or in a new one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's registering")]
async fn the_applications_registering(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = RegisterAccountHandler::new(RegisteringWith {
        accounts: PostgresAccounts::accounts(Refusing {
            store: postgres.projecting(),
            refusing: Arc::clone(&world.refusing),
        }),
        by_address: Arc::clone(&postgres.kept.by_address) as _,
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "registering")
        .handle_command(handler)
        .expect("registered");
    validation(world, "registering")
        .register_command(RegisterAccountValidator)
        .expect("registered");
}

/// Confirming, and asking what a link to confirm is worth, are put in the mediator registering
/// stood up, beside registering, over the same accounts, links and validation.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where no mediator,
/// or no validation, stands in front of it yet; where the mediator already has a handler for what
/// it stands up; or where the validation already has a validator for it, or was left poisoned by a
/// validator that panicked.
#[given(expr = "the application's confirming")]
async fn the_applications_confirming(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(Paired {
        store: postgres.projecting(),
        pairing: Arc::clone(&world.confirmations.pairing),
    });
    let worth = WhatAConfirmationLinkIsWorthHandler::new(Arc::clone(&accounts), world.links());
    let handler = ConfirmEmailAddressHandler::new(ConfirmingWith {
        accounts,
        links: world.links(),
        passwords: Arc::new(Argon2PasswordHasher::over(Arc::new(Argon2id::default()))),
        handled: postgres.handled(),
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "confirming")
        .register_command(ConfirmEmailAddressValidator)
        .expect("registered");
    let mediator = mediator(world, "confirming");
    mediator.handle_command(handler).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Put in the mediator registering stands up, over the same accounts, queue, record of emails
/// written, requests already handled and links, so that confirming, stood up beside it, reads the
/// links it sends.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's sending of the confirmation link again")]
async fn the_applications_sending_again(world: &mut Accounts) {
    the_applications_registering(world).await;
    let postgres = stood_up(world).await;
    let handler = SendConfirmationLinkAgainHandler::new(SendingAgainWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    mediator(world, "sending the link again")
        .handle_command(handler)
        .expect("registered");
}

/// Signing in's handler over the accounts, the accounts found by their address, and the
/// application's password hasher; and signing in with Google's beside it, as the application has
/// the two.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's signing in")]
#[given(expr = "the application's signing in with Google")]
async fn the_applications_signing_in(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let hasher = the_application_hasher(world).await;
    let handler = SignInHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.by_address) as _,
        Arc::new(Interrupting {
            hasher,
            while_checking: Arc::clone(&world.while_checking.0),
        }),
    );
    let google = SignInWithGoogleHandler::new(SigningInWithGoogleWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        by_address: Arc::clone(&postgres.kept.by_address) as _,
        by_google: Arc::new(WatchedGoogle {
            read_model: Arc::clone(&postgres.kept.by_google),
            next: Arc::clone(&world.google_finding),
        }),
        addresses: postgres.addresses(),
    });
    // Beside whatever was stood up before it, as every other part is.
    let mediator = if world.mediator.is_some() {
        mediator(world, "signing in")
    } else {
        a_mediator(world, &postgres)
    };
    mediator.handle_command(handler).expect("registered");
    mediator.handle_command(google).expect("registered");
}

// Validated first, though asking has no rules of its own, so that what stands beside it in the
// mediator is validated too.
/// Stands up the application's asking to set a password, in the mediator already there or in a new
/// one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's asking to set a password")]
async fn the_applications_asking_to_set_a_password(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = AskToSetPasswordHandler::new(AskingToSetPasswordWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "asking to set a password")
        .handle_command(handler)
        .expect("registered");
}

/// Over the accounts found by their address, which the scenario can have forget an account just
/// after finding it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's asking for a way back in")]
async fn the_applications_asking_for_a_way_back_in(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = ResetPasswordHandler::new(ResettingWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        by_address: Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "asking for a way back in")
        .handle_command(handler)
        .expect("registered");
    validation(world, "asking for a way back in")
        .register_command(ResetPasswordValidator)
        .expect("registered");
}

/// Setting, and asking what a link to set a new password is worth, are put in the mediator asking
/// for a way back in, or asking to set a password, stood up, over the same accounts, links and
/// record of requests carried out, with the application's password hasher.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where no mediator, or no validation, stands in
/// front of it yet; where the mediator already has a handler for what it stands up; or where the
/// validation already has a validator for it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's setting of new passwords")]
async fn the_applications_setting(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let worth = WhatASetNewPasswordLinkIsWorthHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        world.links(),
        postgres.handled(),
    );
    let handler = SetNewPasswordHandler::new(SettingWith {
        // Its loads taken in pairs once the scenario says so, so that two settings sent at once
        // have both read the account before either goes on, in the reading and in the writing.
        accounts: PostgresAccounts::accounts(Paired {
            store: postgres.projecting(),
            pairing: Arc::clone(&world.confirmations.pairing),
        }),
        links: world.links(),
        passwords: passwords as Arc<dyn PasswordHasher>,
        handled: postgres.handled(),
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "setting a new password")
        .register_command(SetNewPasswordValidator)
        .expect("registered");
    let mediator = mediator(world, "setting a new password");
    mediator.handle_command(handler).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Put in the mediator asking for a way back in stood up, over the same accounts, with the
/// application's password hasher and the email queue.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where no mediator, or no validation, stands in
/// front of it yet; where the mediator already has a handler for what it stands up; or where the
/// validation already has a validator for it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of passwords")]
async fn the_applications_changing_passwords(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let handler = ChangePasswordHandler::new(ChangingWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        passwords: passwords as Arc<dyn PasswordHasher>,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "changing a password")
        .register_command(ChangePasswordValidator)
        .expect("registered");
    mediator(world, "changing a password")
        .handle_command(handler)
        .expect("registered");
}

/// Stands up the application's changing of names, in the mediator already there or in a new one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of names")]
async fn the_applications_changing_names(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = ChangeNameHandler::new(PostgresAccounts::accounts(postgres.projecting()));
    // Beside what is already stood up, as a tournament's pages name an account by what it is called
    // now, so that a scenario about them can change it. So it comes after the application's
    // tournaments, which stand up a mediator of their own.
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "changing a name")
        .handle_command(handler)
        .expect("registered");
    validation(world, "changing a name")
        .register_command(ChangeNameValidator)
        .expect("registered");
}

/// Asking to move, moving and asking what a link to move is worth, put in the mediator registering
/// stands up, beside registering, over the same accounts, queue and links, with the application's
/// password hasher.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where the mediator already has a handler for what
/// it stands up; or where the validation already has a validator for it, or was left poisoned by a
/// validator that panicked.
#[given(expr = "the application's changing of email addresses")]
async fn the_applications_changing_email_addresses(world: &mut Accounts) {
    the_applications_registering(world).await;
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let asking = AskToChangeEmailAddressHandler::new(AskingToMoveWith {
        accounts: Arc::clone(&accounts),
        // Which the scenario can have forget an account just after finding it, as asking for a way
        // back in's can.
        by_address: Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
        addresses: postgres.addresses(),
        passwords: passwords as Arc<dyn PasswordHasher>,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        links: world.links(),
    });
    let moving = ChangeEmailAddressHandler::new(MovingWith {
        accounts: Arc::clone(&accounts),
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        links: world.links(),
    });
    let worth = WhatAMovingLinkIsWorthHandler::new(accounts, world.links());
    validation(world, "asking to move an account")
        .register_command(AskToChangeEmailAddressValidator)
        .expect("registered");
    let mediator = mediator(world, "moving an account");
    mediator.handle_command(asking).expect("registered");
    mediator.handle_command(moving).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Finding profiles, asked in a read-only transaction, as every query is, with the application's
/// password hasher beside it, for the accounts given a password.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's finding of profiles")]
async fn the_applications_finding_of_profiles(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    the_application_hasher(world).await;
    let handler = AccountProfileHandler::new(PostgresAccounts::accounts(postgres.projecting()));
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

/// Finding what every page needs to know of the account signed in to, asked in a read-only
/// transaction, as every query is, with the application's password hasher beside it, for the
/// accounts given a password.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's finding of signed in accounts")]
async fn the_applications_finding_of_signed_in_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    the_application_hasher(world).await;
    let handler = SignedInAccountHandler::new(Arc::clone(&postgres.kept.confirmed) as _);
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

// The table put out of reach rather than a store that refuses, so that the events are refused to
// whatever reads them, by the store or by a statement of its own.
/// Refuses every reading of the events from now on, by taking their table away.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says, or the table is not
/// there to be taken.
#[given(expr = "the events refuse to be read")]
async fn the_events_refuse_to_be_read(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    sqlx::query("alter table events rename to events_out_of_reach")
        .execute(&mut postgres.kept.database.connect().await)
        .await
        .expect("taken away");
}

/// What the accounts page asks of the application: giving roles, over the accounts found by their
/// address, and taking them and listing who holds them, over the accounts found by the roles they
/// hold.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's accounts")]
async fn the_applications_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let giving = AddRoleHandler::new(
        Arc::clone(&accounts),
        Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
    );
    let taking = RemoveRoleHandler::new(
        Arc::clone(&accounts),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(giving).expect("registered");
    mediator.handle_command(taking).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(AccountsWithRoleHandler::new(
            Arc::clone(&accounts),
            Arc::clone(&postgres.kept.by_role) as _,
        ))
        .expect("registered");
    validation(world, "giving a role")
        .register_command(AddRoleValidator)
        .expect("registered");
}

/// Making keys, with the keys the site makes, and listing an account's keys, asked in a read-only
/// transaction, as every query is.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's creating of API keys")]
async fn the_applications_creating_of_api_keys(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let making = CreateApiKeyHandler::new(Arc::clone(&accounts), Arc::new(CryptoApiKeys));
    // Put in the mediator already there where something has stood one up, as registering is, so
    // that a scenario about another part can give an account a key; the queries' transaction is
    // added only to a mediator this stands up, since one already there has its own or asks none.
    if world.mediator.is_none() {
        a_mediator(world, &postgres).add_query_behaviour(ReadOnlyTransactionBehaviour::new(
            Arc::clone(&postgres.kept.unit_of_work),
        ));
    }
    let mediator = mediator(world, "making a key");
    mediator.handle_command(making).expect("registered");
    mediator
        .handle_query(ApiKeysOfAccountHandler::new(accounts))
        .expect("registered");
    validation(world, "making a key")
        .register_command(CreateApiKeyValidator)
        .expect("registered");
}

/// Making keys, as creating them is stood up, and knowing who a key sent belongs to, asked of the
/// accounts by API key, as every request an app makes asks it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's identifying of API keys")]
async fn the_applications_identifying_of_api_keys(world: &mut Accounts) {
    the_applications_creating_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "knowing who a key belongs to")
        .handle_query(IdentifyApiKeyHandler::new(
            Arc::clone(&postgres.kept.by_api_key) as _,
            Arc::new(CryptoApiKeys),
        ))
        .expect("registered");
}

/// Changing the limits of keys, beside making, listing and knowing them, with the keys found by
/// their ids in the accounts by API key.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of the limits of API keys")]
async fn the_applications_changing_of_the_limits_of_api_keys(world: &mut Accounts) {
    the_applications_identifying_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    let changing = ChangeApiKeyLimitsHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.by_api_key) as _,
    );
    mediator(world, "changing a key's limits")
        .handle_command(changing)
        .expect("registered");
    validation(world, "changing a key's limits")
        .register_command(ChangeApiKeyLimitsValidator)
        .expect("registered");
}

/// Revoking keys, beside making and listing them, and knowing them, so that a key revoked can be
/// shown to be known to nobody.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's revoking of API keys")]
async fn the_applications_revoking_of_api_keys(world: &mut Accounts) {
    the_applications_identifying_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "revoking a key")
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    validation(world, "revoking a key")
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
}

/// Listing the keys of every account, found in the accounts by API key, beside revoking keys and
/// changing their limits, which change what is listed.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's listing of every account's API keys")]
async fn the_applications_listing_of_every_accounts_api_keys(world: &mut Accounts) {
    the_applications_changing_of_the_limits_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "revoking a key")
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    validation(world, "revoking a key")
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
    mediator(world, "listing every account's keys")
        .handle_query(ApiKeysOfEveryAccountHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::clone(&postgres.kept.by_api_key) as _,
        ))
        .expect("registered");
}

/// Asking to forget an account, forgetting it, and asking what a link to confirm forgetting is
/// worth, over the accounts found by their roles, which say who the administrators are.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's forgetting of accounts")]
async fn the_applications_forgetting_of_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let asking = AskToForgetAccountHandler::new(
        Arc::clone(&accounts),
        Arc::clone(&postgres.kept.keeping.queue) as _,
        world.links(),
    );
    let forgetting = ForgetAccountHandler::new(
        Arc::clone(&accounts),
        world.links(),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let worth = WhatAForgettingLinkIsWorthHandler::new(
        accounts,
        world.links(),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(asking).expect("registered");
    mediator.handle_command(forgetting).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// A mediator running each report in a transaction of its own, as whatever found the service down
/// asks it, which reporting is put in once the scenario says where the administrator is.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says.
#[given(expr = "the application's reporting of unreachable services")]
async fn the_applications_reporting_of_unreachable_services(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    a_mediator(world, &postgres);
}

/// Where the site is set up to tell its administrator, which reporting is made with.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where no mediator,
/// or no validation, stands in front of it yet; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the site's administrator is at {string}")]
async fn the_administrator_is_at(world: &mut Accounts, address: String) {
    let postgres = stood_up(world).await;
    let reporting = ReportUnreachableServiceHandler::new(
        Arc::clone(&postgres.kept.keeping.queue) as _,
        postgres.written(),
        &address,
    );
    mediator(world, "reporting a service unreachable")
        .handle_command(reporting)
        .expect("registered");
}

/// Reading the server's log, over the accounts that say who is an administrator and a journal of
/// the scenario's own, asked in a read-only transaction, as every query is. What is in the journal
/// is put there by the scenario's own steps, as the logger would have written it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's server log")]
async fn the_applications_server_log(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let log = Arc::new(JournalServerLog::new(postgres.journal().program()));
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(LogEntriesHandler::new(accounts, log))
        .expect("registered");
}

/// Asking when an account may ask again, which is read from what was written and asked in a
/// read-only transaction as every query is. Asking itself is put in the mediator once the people to
/// ask are named, since they are what its handler is made with.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's asking for emergency access")]
async fn the_applications_asking_for_emergency_access(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = WhenEmergencyAccessMayBeAskedAgainHandler::new(postgres.written());
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

/// Stands up the application's asking for emergency access, with the emergency contacts at
/// `contacts`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
async fn asking_the(world: &mut Accounts, contacts: Vec<String>) {
    let postgres = stood_up(world).await;
    let handler = AskForEmergencyAccessHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.keeping.queue) as _,
        postgres.written(),
        contacts,
    );
    mediator(world, "asking for emergency access")
        .handle_command(handler)
        .expect("registered");
}

/// Puts asking for emergency access, with the emergency contacts at `first` and `second`, in the
/// mediator.
///
/// # Panics
///
/// As `asking_the` does: where the scenario's database cannot be made or reached, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
#[given(expr = "the emergency contacts are at {string} and {string}")]
async fn the_contacts_are_at(world: &mut Accounts, first: String, second: String) {
    asking_the(world, vec![first, second]).await;
}

/// Puts asking for emergency access, with no emergency contacts, in the mediator.
///
/// # Panics
///
/// As `asking_the` does: where the scenario's database cannot be made or reached, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
#[given(expr = "no emergency contacts are set")]
async fn no_contacts(world: &mut Accounts) {
    asking_the(world, Vec::new()).await;
}

/// What is done to tournaments, over the tournaments and the accounts that run them, with every
/// address a tournament has been found at, and the administrator told of what they would want to
/// know of at "administrator@example.com". Accounts are found by their address over the read model
/// the scenario can have forget an account just after finding it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's tournaments")]
async fn the_applications_tournaments(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let with = TournamentsWith {
        tournaments: PostgresAccounts::tournaments(postgres.projecting()),
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        addresses: Arc::clone(&postgres.kept.tournament_addresses) as _,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        administrator_email_address: "administrator@example.com".to_owned(),
    };
    let watched = Arc::new(WatchedAddress {
        read_model: Arc::clone(&postgres.kept.by_address),
        next: Arc::clone(&world.confirmations.address_finding.0),
    });
    let holding = Arc::clone(&world.commentaries.holding);
    let listed = Arc::new(HeldAtOnce {
        read_model: Arc::clone(&postgres.kept.commentaries),
        holding,
    });
    let countries = Arc::clone(&world.world_rankings.listed_countries);
    let headings = Arc::new(NotesHeldAtOnce {
        read_model: Arc::clone(&postgres.kept.manager_notes),
        holding: Arc::clone(&world.manager_notes.holding),
    });
    // Asked inside the request's own transaction, as the rest of what the request reads is.
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        PostgresAccounts::tournaments(postgres.projecting()),
        PostgresAccounts::competitions(postgres.projecting()),
    ));
    let parts = TournamentParts {
        postgres: &postgres,
        with: &with,
        games: &games,
        listed: &listed,
        headings: &headings,
        watched: &watched,
    };
    let mediator = a_mediator(world, &postgres);
    register_tournament_parts(mediator, &parts);
    register_competition_entries(mediator, &parts);
    register_games(mediator, &parts);
    register_competition_pages(mediator, &parts);
    register_public_competitions(mediator, &parts);
    register_public_rankings_and_moves(mediator, &parts);
    // Every query is asked in a read-only transaction. Added here, where it always was among the
    // registrations, so that the order the mediator is put together in is the one it was.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    register_roles_and_events(mediator, &parts);
    register_tournament_lists(mediator, &parts);
    register_website_lists(mediator, &parts);
    mediator
        .handle_query(TournamentsInUnlistedCountriesHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::new(TournamentsByWebsite::new(Arc::clone(
                &postgres.kept.unit_of_work,
            ))),
            countries,
        ))
        .expect("registered");
    register_notes_and_commentaries(mediator, &parts);
    register_scorers_and_representing(mediator, &parts);
    mediator
        .handle_command(UpdateTournamentHandler::new(with))
        .expect("registered");
    let validating = validation(world, "the application's tournaments");
    register_tournament_validators(&validating);
    register_competition_validators(&validating);
}

/// The application's tournaments, with making and revoking keys beside them in the one mediator,
/// and asking what a key may do in a tournament: the key known as every request an app makes knows
/// it, from the accounts by API key, and the part its account has asked of the tournaments by
/// account.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's tournaments and API keys")]
async fn the_applications_tournaments_and_api_keys(world: &mut Accounts) {
    the_applications_tournaments(world).await;
    let postgres = stood_up(world).await;
    let mediator = mediator(world, "making a key");
    mediator
        .handle_command(CreateApiKeyHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::new(CryptoApiKeys),
        ))
        .expect("registered");
    mediator
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    mediator
        .handle_query(WhatAKeyMayDoInTournamentHandler::new(
            IdentifyApiKeyHandler::new(
                Arc::clone(&postgres.kept.by_api_key) as _,
                Arc::new(CryptoApiKeys),
            ),
            Arc::clone(&postgres.kept.tournaments_by_account) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(WhatAReaderMayDoInTournamentHandler::new(Arc::clone(
            &postgres.kept.tournaments_by_account,
        ) as _))
        .expect("registered");
    let validating = validation(world, "making a key");
    validating
        .register_command(CreateApiKeyValidator)
        .expect("registered");
    validating
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
}

/// The application's tournaments, and its games: the ones the tournaments' competitions keep, read
/// from the event store as an operation would.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's games")]
async fn the_applications_games(world: &mut Accounts) {
    the_applications_tournaments(world).await;
    let postgres = stood_up(world).await;
    let games = GamesInARequest {
        games: GamesKeptByCompetitions::new(
            PostgresAccounts::tournaments(postgres.projecting()),
            PostgresAccounts::competitions(postgres.projecting()),
        ),
        unit_of_work: Arc::clone(&postgres.kept.unit_of_work),
    };
    world.tournaments.games = Some(Opaque(Arc::new(games) as Arc<dyn Games>));
}
