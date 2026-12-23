//! What stands behind the application's features about accounts and tournaments: the accounts and
//! tournaments kept in Postgres, on a database of the scenario's own
//! (`infrastructure/support/postgres/kept_accounts.rs`), and each part of the application, stood up
//! over them as the site stands it up, with what the scenarios ask of it put around what it is
//! given. The world and the steps are the application's (`specs/application/support/accounts.rs`
//! and those beside it), which ask what keeps the accounts through `KeepsAccounts` and send what
//! they ask through the mediator put together here. Included by the steps of every feature of the
//! application about accounts.

// Each part of what stands behind the features, kept apart so that each can be read alone.
#[path = "postgres_accounts/accounts.rs"]
mod accounts;
#[path = "postgres_accounts/keeping.rs"]
mod keeping;
#[path = "postgres_accounts/registering.rs"]
mod registering;
#[path = "postgres_accounts/tournaments.rs"]
mod tournaments;

use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::ports::accounts::password_hasher::PasswordHasher;
use croquetscores_application::ports::email::email_address_hasher::EmailAddressHasher;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::anonymisings::anonymising::{
    Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId, CommentaryState};
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::keys::signed_links::SignedLinks;
use croquetscores_infrastructure::passwords::argon2id::Argon2id;
use croquetscores_infrastructure::passwords::imported_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::passwords::sha1_hasher::Sha1PasswordHasher;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres::handled_requests::PostgresHandledRequests;

use crate::accounts::{
    Accounts, KeepsAccounts, KeepsCommentaries, KeepsManagerNotes, KeepsTournaments,
};
use crate::database::ScenarioDatabase;
use crate::imported_passwords::SCENARIOS_SITE_SALT;
use crate::kept_accounts::{KeptAccounts, Store, a_key};
use crate::opaque::Opaque;

#[path = "postgres_accounts/games_in_a_request.rs"]
mod games_in_a_request;
#[path = "postgres_accounts/tournament_parts.rs"]
mod tournament_parts;
#[path = "postgres_accounts/wrapped.rs"]
mod wrapped;

// The server's log is a journal of the scenario's own, which the entries are put in the same way
// for every feature that holds them, so it is one file, found here beside the rest of what keeps
// accounts.
#[path = "../logs/stand_in_journal.rs"]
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

// Registering, asking for a way back in and asking to set a password each stand up the mediator
// when nothing has yet, and are put in the one already there when something has, so that a
// scenario can send a request of one kind carrying the id another kind claimed.
