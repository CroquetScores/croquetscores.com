//! The steps of `players_of_competition.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's targets because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may name; this puts
//! the two together and defines no steps of its own. Listing a competition's players has its own
//! steps in `application/support/listing_competition_players.rs`. What is done to a competition's
//! players before they are listed is each operation's own: entering one, and who a competition has,
//! in `entering_players.rs`; moving one, in `moving_competition_players.rs`, with the way to move
//! written as moving a team writes it, in `moving_teams.rs`; withdrawing one, in
//! `withdrawing_competition_players.rs`; and changing what one carries forward, in
//! `changing_carry_forwards.rs`. Games are not yet operations, so a game is made, and set aside, as
//! asking the games makes one, in `asking_games.rs`. The competition a request asks about is found
//! as correcting one finds it, in `updating_competitions.rs`, and the player named as every request
//! about a competition's player finds them, in `competition_requests.rs`. Beside them are adding
//! blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, and what every feature about
//! adding a competition shares in `adding_competitions.rs`; adding players' in `adding_players.rs`,
//! archiving them in `archiving_players.rs`, restoring them in `restoring_players.rs` and
//! correcting them in `updating_players.rs`; archiving competitions' in
//! `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`; the tournament a
//! request names, in `team_requests.rs`; and what every feature about tournaments shares, the
//! tournament asked about among it, in `application/support/tournaments.rs`. Not a harness of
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
mod listing_competition_players;
#[path = "../../support/moving_competition_players.rs"]
#[allow(dead_code)]
mod moving_competition_players;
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
#[path = "../../support/restoring_players.rs"]
#[allow(dead_code)]
mod restoring_players;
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
            "/../../../specs/rust/application/operations/competitions/players_of_competition.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
