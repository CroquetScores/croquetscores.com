//! The steps of `players_of_tournament.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Listing a tournament's players has its own
//! steps in `application/support/listing_players.rs`; what is done to the players and the
//! competitions before they are listed is in the support of each operation that does it, and the
//! games played in `asking_games.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../../support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../support/adding_blocks.rs"]
#[allow(dead_code)]
mod adding_blocks;
#[path = "../../support/adding_competitions.rs"]
#[allow(dead_code)]
mod adding_competitions;
#[path = "../../support/adding_knockouts.rs"]
#[allow(dead_code)]
mod adding_knockouts;
#[path = "../../support/adding_players.rs"]
#[allow(dead_code)]
mod adding_players;
#[path = "../../support/archiving_competitions.rs"]
#[allow(dead_code)]
mod archiving_competitions;
#[path = "../../support/archiving_players.rs"]
#[allow(dead_code)]
mod archiving_players;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/asking_games.rs"]
#[allow(dead_code)]
mod asking_games;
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
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/listing_players.rs"]
mod listing_players;
#[path = "../../support/moving_competitions.rs"]
#[allow(dead_code)]
mod moving_competitions;
#[path = "../../support/moving_players.rs"]
#[allow(dead_code)]
mod moving_players;
#[path = "../../support/moving_teams.rs"]
#[allow(dead_code)]
mod moving_teams;
#[path = "../../../infrastructure/support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
#[path = "../../support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../../../infrastructure/support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../../support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../support/removing_competition_players.rs"]
#[allow(dead_code)]
mod removing_competition_players;
#[path = "../../support/sending_again.rs"]
#[allow(dead_code)]
mod sending_again;
#[path = "../../support/signing_in.rs"]
#[allow(dead_code)]
mod signing_in;
#[path = "../../support/signing_in_with_google.rs"]
#[allow(dead_code)]
mod signing_in_with_google;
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
#[path = "../../support/withdrawing_competition_players.rs"]
#[allow(dead_code)]
mod withdrawing_competition_players;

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
            "/../../../specs/rust/application/operations/tournaments/players_of_tournament.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
