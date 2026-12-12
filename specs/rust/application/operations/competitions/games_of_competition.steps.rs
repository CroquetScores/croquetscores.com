//! The steps of `games_of_competition.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Listing a competition's games has its own
//! steps in `application/support/listing_games.rs`. Adding a game is `adding_games.rs`'s, archiving
//! one `archiving_games.rs`'s, withdrawing one `withdrawing_games.rs`'s, withdrawing a player
//! `withdrawing_competition_players.rs`'s, and the game a request names `game_requests.rs`'s.
//! Entering a player is `entering_players.rs`'s, and the player a request names is found as every
//! request about a competition's player finds them, in `competition_requests.rs`. The competition a
//! request asks about is found as correcting one finds it, in `updating_competitions.rs`. Beside
//! them are adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, tests' in
//! `adding_tests.rs`, and what every feature about adding a competition shares, an Advantage
//! competition among it, in `adding_competitions.rs`; adding players' in `adding_players.rs`;
//! adding teams' in `adding_teams.rs`, their players' in `adding_team_players.rs`, and correcting
//! one in `updating_team_players.rs`; archiving competitions' in `archiving_competitions.rs`, and
//! tournaments' in `archiving_tournaments.rs`; the tournament a request asks about, and a team by
//! its name, in `team_requests.rs`, and the team looked at in `team_player_requests.rs`; and what
//! every feature about tournaments shares, the tournament asked about among it, in
//! `application/support/tournaments.rs`. A tournament's player is renamed in the tournament as it
//! is kept, in `asking_games.rs`, rather than as a manager updates them, since
//! `updating_players.rs` and `updating_team_players.rs` both say "the update calls the player" and
//! only one can be included. The accounts the scenarios sign in to are registered, confirmed, taken
//! hold of and forgotten as every feature about accounts does it, in `registering.rs`,
//! `confirming.rs`, `sending_again.rs`, `signing_in.rs` and `signing_in_with_google.rs`, with what
//! stands behind them in `database.rs`, `kept_accounts.rs`, `old_site.rs` and `opaque.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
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
#[path = "../../support/archiving_competitions.rs"]
#[allow(dead_code)]
mod archiving_competitions;
#[path = "../../support/archiving_games.rs"]
#[allow(dead_code)]
mod archiving_games;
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
#[path = "../../support/game_requests.rs"]
mod game_requests;
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/listing_games.rs"]
mod listing_games;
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
#[path = "../../support/updating_team_players.rs"]
#[allow(dead_code)]
mod updating_team_players;
#[path = "../../support/withdrawing_competition_players.rs"]
#[allow(dead_code)]
mod withdrawing_competition_players;
#[path = "../../support/withdrawing_games.rs"]
#[allow(dead_code)]
mod withdrawing_games;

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
            "/../../../specs/rust/application/operations/competitions/games_of_competition.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
