//! The steps of `administrators.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Giving an account a role and taking it away,
//! the moment, and what was refused are `application/support/accounts.rs`'s, and having an account
//! confirmed `registering.rs`'s. What an administrator asks is each operation's own: archiving the
//! tournament `archiving_tournaments.rs`'s, with what it recorded in `tournaments.rs`; listing its
//! managers `listing_managers.rs`'s; listing a competition's games `listing_games.rs`'s, its
//! players `listing_competition_players.rs`'s, which counts carry forwards as
//! `changing_carry_forwards.rs` names them, and a test's players `listing_test_players.rs`'s; and
//! adding a game `adding_games.rs`'s. A competition's player as it keeps them is
//! `competition_requests.rs`'s. Beside them are creating tournaments' and what every feature about
//! tournaments shares in `tournaments.rs`; adding blocks' in `adding_blocks.rs` and tests' in
//! `adding_tests.rs`, with what every competition added shares in `adding_competitions.rs`; adding
//! a tournament's players' in `adding_players.rs`; adding teams' in `adding_teams.rs`, and their
//! players' in `adding_team_players.rs`; entering players in `entering_players.rs`; the competition
//! a request asks about in `updating_competitions.rs`; and what every request about a team shares
//! in `team_requests.rs`, and every request about a team's player in `team_player_requests.rs`. Not
//! a harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).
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
#[allow(dead_code)]
mod adding_games;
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
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/changing_carry_forwards.rs"]
#[allow(dead_code)]
mod changing_carry_forwards;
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
#[path = "../../support/listing_competition_players.rs"]
#[allow(dead_code)]
mod listing_competition_players;
#[path = "../../support/listing_games.rs"]
#[allow(dead_code)]
mod listing_games;
#[path = "../../support/listing_managers.rs"]
#[allow(dead_code)]
mod listing_managers;
#[path = "../../support/listing_test_players.rs"]
#[allow(dead_code)]
mod listing_test_players;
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
            "/../../../specs/rust/application/operations/tournaments/administrators.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
