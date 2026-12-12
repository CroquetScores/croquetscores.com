//! The steps of `add_game.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Adding a game has its own steps in
//! `application/support/adding_games.rs`, and whether the competition has any games left is read as
//! removing a player reads it, in `removing_competition_players.rs`. Entering a player, and who a
//! competition has and in what order, are entering a player's, in `entering_players.rs`;
//! withdrawing one is `withdrawing_competition_players.rs`'s. The competition a request asks about
//! is found as correcting one finds it, in `updating_competitions.rs`, and what it last recorded as
//! entering a player reads it. Beside them are adding blocks' in `adding_blocks.rs`, knockouts' in
//! `adding_knockouts.rs`, losers knockouts' in `adding_losers_knockouts.rs`, tests' in
//! `adding_tests.rs`, and what every feature about adding a competition shares, the rule broken
//! among it, in `adding_competitions.rs`; adding players' in `adding_players.rs` and archiving them
//! in `archiving_players.rs`; adding teams' in `adding_teams.rs`, their players' in
//! `adding_team_players.rs` and archiving one in `archiving_team_players.rs`; archiving
//! competitions' in `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`;
//! the team and the player a request names, in `team_requests.rs` and `team_player_requests.rs`;
//! and what every feature about tournaments shares, the tournament asked about and whether anything
//! more is recorded of it among it, in `application/support/tournaments.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (`AI.md`
//! section 1).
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
#[path = "../../support/adding_games.rs"]
mod adding_games;
#[path = "../../support/adding_knockouts.rs"]
#[allow(dead_code)]
mod adding_knockouts;
#[path = "../../support/adding_losers_knockouts.rs"]
#[allow(dead_code)]
mod adding_losers_knockouts;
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
#[path = "../../support/archiving_competitions.rs"]
#[allow(dead_code)]
mod archiving_competitions;
#[path = "../../support/archiving_players.rs"]
#[allow(dead_code)]
mod archiving_players;
#[path = "../../support/archiving_team_players.rs"]
#[allow(dead_code)]
mod archiving_team_players;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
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
            "/../../../specs/rust/application/operations/competitions/add_game.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
