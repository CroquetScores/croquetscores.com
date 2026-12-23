//! What stands behind the application's features about accounts and tournaments, in
//! `support/postgres/postgres_accounts.rs`: each part of the application about tournaments and
//! their games, stood up as the site stands it up.

use super::games_in_a_request::GamesInARequest;
use super::tournament_parts::{
    TournamentParts, register_competition_entries, register_competition_pages,
    register_competition_validators, register_games, register_notes_and_commentaries,
    register_public_competitions, register_public_rankings_and_moves, register_roles_and_events,
    register_scorers_and_representing, register_tournament_lists, register_tournament_parts,
    register_tournament_validators, register_website_lists,
};
use super::wrapped::{HeldAtOnce, NotesHeldAtOnce, WatchedAddress};
use crate::accounts::Accounts;
use crate::opaque::Opaque;
use croquetscores_application::operations::accounts::api_keys::create_api_key::{
    CreateApiKeyHandler, CreateApiKeyValidator,
};
use croquetscores_application::operations::accounts::api_keys::identify_api_key::IdentifyApiKeyHandler;
use croquetscores_application::operations::accounts::api_keys::revoke_api_key::{
    RevokeApiKeyHandler, RevokeApiKeyValidator,
};
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournamentHandler;
use croquetscores_application::operations::tournaments::itself::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDoInTournamentHandler, WhatAReaderMayDoInTournamentHandler,
};
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountriesHandler;
use croquetscores_application::ports::tournaments::games::{Games, GamesKeptByCompetitions};
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use cucumber::given;
use std::sync::Arc;

use super::{PostgresAccounts, a_mediator, mediator, stood_up, validation};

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
