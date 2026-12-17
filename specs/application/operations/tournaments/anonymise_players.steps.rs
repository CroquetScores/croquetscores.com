//! The steps of `anonymise_players.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name, and the
//! store behind them rewrites a player's events as the site's does; this puts the two together and
//! defines no steps of its own. Anonymising players has its own steps in
//! `application/support/anonymising_players.rs`; the rest are those of the tournaments, players,
//! games and pages the feature reads back. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).
#[path = "../../support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../support/adding_blocks.rs"]
#[allow(dead_code)]
mod adding_blocks;
#[path = "../../support/adding_competitions.rs"]
#[allow(dead_code)]
mod adding_competitions;
#[path = "../../support/adding_games.rs"]
#[allow(dead_code)]
mod adding_games;
#[path = "../../support/adding_knockouts.rs"]
#[allow(dead_code)]
mod adding_knockouts;
#[path = "../../support/adding_players.rs"]
#[allow(dead_code)]
mod adding_players;
#[path = "../../support/adding_team_players.rs"]
#[allow(dead_code)]
mod adding_team_players;
#[path = "../../support/adding_teams.rs"]
#[allow(dead_code)]
mod adding_teams;
#[path = "../../support/adding_tests.rs"]
#[allow(dead_code)]
mod adding_tests;
#[path = "../../support/anonymising_players.rs"]
mod anonymising_players;
#[path = "../../support/archiving_competitions.rs"]
#[allow(dead_code)]
mod archiving_competitions;
#[path = "../../support/archiving_players.rs"]
#[allow(dead_code)]
mod archiving_players;
#[path = "../../support/archiving_team_players.rs"]
#[allow(dead_code)]
mod archiving_team_players;
#[path = "../../support/archiving_teams.rs"]
#[allow(dead_code)]
mod archiving_teams;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/asking_for_tournament_fingerprints.rs"]
#[allow(dead_code)]
mod asking_for_tournament_fingerprints;
#[path = "../../support/asking_games.rs"]
#[allow(dead_code)]
mod asking_games;
#[path = "../../support/commentaries.rs"]
#[allow(dead_code)]
mod commentaries;
#[path = "../../support/competition_requests.rs"]
#[allow(dead_code)]
mod competition_requests;
#[path = "../../support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../support/entering_players.rs"]
#[allow(dead_code)]
mod entering_players;
#[path = "../../support/game_requests.rs"]
#[allow(dead_code)]
mod game_requests;
#[path = "../../../infrastructure/support/imported_passwords.rs"]
#[allow(dead_code)]
mod imported_passwords;
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/listing_games.rs"]
#[allow(dead_code)]
mod listing_games;
#[path = "../../support/listing_players.rs"]
#[allow(dead_code)]
mod listing_players;
#[path = "../../support/manager_notes.rs"]
#[allow(dead_code)]
mod manager_notes;
#[path = "../../support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../../support/pairing_players.rs"]
#[allow(dead_code)]
mod pairing_players;
#[path = "../../../infrastructure/support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../../support/reading_tournament_events.rs"]
#[allow(dead_code)]
mod reading_tournament_events;
#[path = "../../support/reading_tournament_pages.rs"]
#[allow(dead_code)]
mod reading_tournament_pages;
#[path = "../../support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../support/searching.rs"]
#[allow(dead_code)]
mod searching;
#[path = "../../support/searching_players_of_websites.rs"]
#[allow(dead_code)]
mod searching_players_of_websites;
#[path = "../../support/sending_again.rs"]
#[allow(dead_code)]
mod sending_again;
#[path = "../../support/signing_in.rs"]
#[allow(dead_code)]
mod signing_in;
#[path = "../../support/signing_in_with_google.rs"]
#[allow(dead_code)]
mod signing_in_with_google;
#[path = "../../support/team_player_requests.rs"]
#[allow(dead_code)]
mod team_player_requests;
#[path = "../../support/team_requests.rs"]
#[allow(dead_code)]
mod team_requests;
#[path = "../../support/tournaments.rs"]
#[allow(dead_code)]
mod tournaments;
#[path = "../../support/updating_competitions.rs"]
#[allow(dead_code)]
mod updating_competitions;
#[path = "../../support/updating_players.rs"]
#[allow(dead_code)]
mod updating_players;

use accounts::Accounts;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Accounts::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_ref()?
                        .downcast_ref::<std::sync::Arc<postgres_accounts::PostgresAccounts>>()
                        .map(|postgres| postgres.database())
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/application/operations/tournaments/anonymise_players.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
