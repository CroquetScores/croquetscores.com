//! The composition root, in `serving/server.rs`: the operations the site and the export are given,
//! and the read models and passwords they are given with.

use super::accounts::give_the_api_keys_their_operations;
use super::admin::{
    give_the_admin_its_administration, give_the_admin_its_competitions, give_the_admin_its_lists,
    give_the_admin_its_notes, give_the_admin_its_players, give_the_admin_its_teams,
};
use super::api::give_the_api_its_operations;
use super::pages::{
    give_the_help_its_search, give_the_home_page_its_operations,
    give_the_notes_and_commentaries_their_operations, give_the_search_its_operations,
    give_the_sitemap_its_operations, give_the_tournament_pages_their_operations,
};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_infrastructure::config::Config;
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::passwords::argon2id::Argon2id;
use croquetscores_infrastructure::passwords::imported_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::passwords::sha1_hasher::Sha1PasswordHasher;
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::read_models::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournaments::Tournaments;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use sha2::Digest;
use sha2::Sha256;
use std::sync::Arc;

use super::application::Application;
use super::event_store::ApplicationEventStore;

/// Every operation of the site's that is handed nothing of the site's own, registered with its
/// mediator: what the site is served with, and what the administrator's programs that ask the
/// application, such as the export, are given, so that the two are one list.
///
/// # Errors
///
/// Where an operation is registered twice, as each `give_` says.
pub fn give_the_site_its_operations(application: &mut Application) -> Result<(), Refused> {
    give_the_api_its_operations(application)
        .and_then(|()| give_the_sitemap_its_operations(application))
        .and_then(|()| give_the_home_page_its_operations(application))
        .and_then(|()| give_the_search_its_operations(application))
        .and_then(|()| give_the_tournament_pages_their_operations(application))
        .and_then(|()| give_the_notes_and_commentaries_their_operations(application))
        .and_then(|()| give_the_help_its_search(application))
        .and_then(|()| give_the_api_keys_their_operations(application))
        .and_then(|()| give_the_admin_its_lists(application))
        .and_then(|()| give_the_admin_its_players(application))
        .and_then(|()| give_the_admin_its_teams(application))
        .and_then(|()| give_the_admin_its_competitions(application))
        .and_then(|()| give_the_admin_its_notes(application))
        .and_then(|()| give_the_admin_its_administration(application))
}

/// What the export of the tournaments asks besides what the site does: the marks of each
/// tournament of a website, which say which tournaments have changed since the last run
/// (`cli/export_tournaments.feature`). No page asks for them, so the site is not given them.
///
/// # Errors
///
/// Where they are registered already.
pub fn give_the_export_its_operations(application: &mut Application) -> Result<(), Refused> {
    let by_website = Arc::new(TournamentsByWebsite::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(TournamentFingerprintsHandler::new(by_website))
}

// Made in one place for the test control and the API alike, as the tournaments are.
pub(super) fn competitions_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<CompetitionState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: CompetitionId, events: &[Event]| {
            Competition::from_stream(id, events)
                .map(Into::into)
                .map_err(|failure| failure.code().into())
        },
    ))
}

// A tournament's notes, as the event store keeps them, for the test control and the admin alike.
pub(super) fn notes_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<ManagerNoteState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: ManagerNoteId, events: &[Event]| {
            ManagerNote::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

// Made in one place for the test control and the API alike, as the accounts are.
pub(super) fn tournaments_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<TournamentState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: TournamentId, events: &[Event]| {
            Tournament::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

// Made in one place for the test control and the API alike, so that an account the one changes is
// loaded by the other from the same events, read the same way.
pub(super) fn accounts_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| as_refusal(failure).into())
        },
    ))
}

// The salt of an account the test control brings over as the import did, made from the salt of the
// imported passwords, which the settings hold: the first sixteen bytes of its SHA-256, in base64,
// as an imported account's sixteen bytes are written. Made rather than written here, so that no
// salt is written in the code, and the same for every account, so that the same account made twice
// has the same hash. Sixteen bytes of a hash say nothing anyone could use of the salt they are
// made from, and an account brought over is kept only on a site given the token, over a database
// the specs made and drop.
pub(super) fn account_salt_from(site_salt: &str) -> String {
    STANDARD.encode(&Sha256::digest(site_salt.as_bytes())[..16])
}

// The passwords, hashed and checked today's way, and as imported for an account brought over by
// the import, with the imported passwords' salt from the settings, and the SHA-1 hasher's own,
// for the control to bring an account over with. Without the salt an account brought over
// matches no password.
pub(super) fn passwords_of(
    config: &Config,
) -> (Arc<ImportedPasswordHasher>, Option<Sha1Passwords>) {
    // The settings never hold a blank salt, which is the one the SHA-1 hasher refuses.
    let sha1 = config.imported_password_salt.as_deref().and_then(|salt| {
        let hasher = Sha1PasswordHasher::new(Some(salt)).ok()?;
        Some(Sha1Passwords {
            hasher: Arc::new(hasher),
            account_salt: account_salt_from(salt),
        })
    });
    let passwords = Arc::new(ImportedPasswordHasher::new(
        Arc::new(Argon2id::default()),
        sha1.as_ref().map(|sha1| Arc::clone(&sha1.hasher)),
    ));
    (passwords, sha1)
}

// The SHA-1 hasher, and the salt the control gives an account it brings over, both made from
// the imported passwords' salt in the settings, so that a site with none has neither.
pub(super) struct Sha1Passwords {
    pub(super) hasher: Arc<Sha1PasswordHasher>,
    pub(super) account_salt: String,
}

// The one mediator, and the order its behaviours run in. Validation stands first in both lines and
// is the same behaviour in each, so that a request that was never going to be carried out is
// refused before it costs a connection, and a validator is registered once whichever side its
// request comes in on. Behind it a command gets a transaction it can write in, and a query one it
// cannot, except for the few commands that say they run their own, which the transaction
// behaviour gives none.
pub(super) fn put_together(unit_of_work: &Arc<UnitOfWork>) -> (Mediator, ValidationBehaviour) {
    let mut mediator = Mediator::default();
    let validation = ValidationBehaviour::default();

    mediator.add_command_behaviour(validation.clone());
    mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(unit_of_work)));

    mediator.add_query_behaviour(validation.clone());
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(unit_of_work)));

    (mediator, validation)
}

// Every read model, each given every event as it is appended. The same list the rebuild makes
// again (read_models/rebuild.rs), written out twice because the rebuild's is of what it can make
// again and this is of what is projected, and the two traits are not one; nothing holds them
// together yet, so a read model added to either is added to both. The rebuild through the site
// (`Application::rebuild_read_models`, rebuilding_read_models.feature) empties every table a
// rebuild fills before it makes them again, so one left out of the rebuild is left empty there,
// though only a scenario that reads it would say so.
pub(super) fn read_models(
    unit_of_work: &Arc<UnitOfWork>,
    hash_key: &str,
) -> Vec<Box<dyn Projection<Event>>> {
    let on = || Arc::clone(unit_of_work);
    vec![
        Box::new(AccountsByEmailAddress::new(
            on(),
            Arc::new(KeyedEmailAddressHasher::new(hash_key)),
        )),
        Box::new(AccountsByGoogleAccount::new(on(), hash_key)),
        Box::new(AccountsByRole::new(on())),
        Box::new(ConfirmedAccounts::new(on())),
        Box::new(AccountsByApiKey::new(on())),
        Box::new(AccountNames::new(on())),
        Box::new(TournamentsByAddress::new(on())),
        Box::new(Tournaments::new(on())),
        Box::new(TournamentsByAccount::new(on())),
        Box::new(TournamentContents::new(on())),
        Box::new(CompetitionGames::new(on())),
        Box::new(SearchByWebsite::new(on())),
        Box::new(ManagerNotesByTournament::new(on())),
        Box::new(CommentariesByTournament::new(on())),
    ]
}
