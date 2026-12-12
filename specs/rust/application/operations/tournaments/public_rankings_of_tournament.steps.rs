//! The steps of `public_rankings_of_tournament.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's targets because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may
//! name; this puts the two together and defines no steps of its own. Reading a tournament's
//! rankings has its own steps in `application/support/reading_public_rankings.rs`, kept as every
//! public page is in `reading_tournament_pages.rs`. Beside them are adding a tournament's players'
//! in `adding_players.rs`; changing a player's world ranking name in
//! `changing_world_ranking_names.rs`, and a team player's in
//! `changing_team_player_world_ranking_names.rs`; archiving competitions' in
//! `archiving_competitions.rs`; adding blocks' in `adding_blocks.rs`, knockouts' in
//! `adding_knockouts.rs`, losers knockouts' in `adding_losers_knockouts.rs` and Swisses' in
//! `adding_swisses.rs`, with what every competition added shares in `adding_competitions.rs`;
//! updating knockouts' in `updating_knockouts.rs`, with what every update shares in
//! `updating_competitions.rs`; adding tests' in `adding_tests.rs`; adding teams' in
//! `adding_teams.rs`, and archiving them in `archiving_teams.rs`; adding a team's players' in
//! `adding_team_players.rs`, and archiving them in `archiving_team_players.rs`; archiving
//! tournaments' in `archiving_tournaments.rs`; entering, moving, withdrawing and removing players,
//! carrying forward, and playing, withdrawing and archiving games, all directly, in
//! `asking_games.rs`; starting commentaries and adding comments in `commentaries.rs`; adding and
//! editing manager notes in `manager_notes.rs`; taking the kept events away in
//! `identifying_api_keys.rs`, which stands on the keys made in `making_api_keys.rs`; what every
//! request about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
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
#[path = "../../support/adding_losers_knockouts.rs"]
#[allow(dead_code)]
mod adding_losers_knockouts;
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
#[path = "../../support/archiving_competitions.rs"]
#[allow(dead_code)]
mod archiving_competitions;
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
#[path = "../../support/changing_team_player_world_ranking_names.rs"]
#[allow(dead_code)]
mod changing_team_player_world_ranking_names;
#[path = "../../support/changing_world_ranking_names.rs"]
#[allow(dead_code)]
mod changing_world_ranking_names;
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
#[path = "../../support/reading_public_rankings.rs"]
mod reading_public_rankings;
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
#[path = "../../support/updating_competitions.rs"]
#[allow(dead_code)]
mod updating_competitions;
#[path = "../../support/updating_knockouts.rs"]
#[allow(dead_code)]
mod updating_knockouts;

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
            "/../../../specs/rust/application/operations/tournaments/public_rankings_of_tournament.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
