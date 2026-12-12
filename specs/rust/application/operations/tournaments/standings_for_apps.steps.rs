//! The steps of `standings_for_apps.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Asking for the standings has its own steps in
//! `application/support/reading_standings_for_apps.rs`, and what was answered is kept as
//! `reading_tournament_pages.rs` keeps a page. Beside them are adding a tournament's players' in
//! `adding_players.rs`; adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`
//! and Swisses' in `adding_swisses.rs`, with what every competition added shares in
//! `adding_competitions.rs`; archiving tournaments' in `archiving_tournaments.rs`; entering and
//! withdrawing players, and playing and archiving games, all directly, in `asking_games.rs`; and
//! what every feature about tournaments shares in `application/support/tournaments.rs`. The rest
//! are included because those name them. Not a harness of cargo's: cucumber reads the feature and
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
#[path = "../../support/adding_swisses.rs"]
#[allow(dead_code)]
mod adding_swisses;
#[path = "../../support/adding_team_players.rs"]
#[allow(dead_code)]
mod adding_team_players;
#[path = "../../support/adding_teams.rs"]
#[allow(dead_code)]
mod adding_teams;
#[path = "../../support/adding_tests.rs"]
#[allow(dead_code)]
mod adding_tests;
#[path = "../../support/archiving_team_players.rs"]
#[allow(dead_code)]
mod archiving_team_players;
#[path = "../../support/archiving_teams.rs"]
#[allow(dead_code)]
mod archiving_teams;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/asking_games.rs"]
#[allow(dead_code)]
mod asking_games;
#[path = "../../support/commentaries.rs"]
#[allow(dead_code)]
mod commentaries;
#[path = "../../support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../support/identifying_api_keys.rs"]
#[allow(dead_code)]
mod identifying_api_keys;
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/making_api_keys.rs"]
#[allow(dead_code)]
mod making_api_keys;
#[path = "../../support/manager_notes.rs"]
#[allow(dead_code)]
mod manager_notes;
#[path = "../../../infrastructure/support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
#[path = "../../support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../../../infrastructure/support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../../support/reading_standings_for_apps.rs"]
mod reading_standings_for_apps;
#[path = "../../support/reading_tournament_pages.rs"]
#[allow(dead_code)]
mod reading_tournament_pages;
#[path = "../../support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../support/resetting.rs"]
#[allow(dead_code)]
mod resetting;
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
            "/../../../specs/rust/application/operations/tournaments/standings_for_apps.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
