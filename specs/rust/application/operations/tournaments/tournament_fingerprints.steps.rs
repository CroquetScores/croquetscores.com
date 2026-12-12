//! The steps of `tournament_fingerprints.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's targets because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may
//! name; this puts the two together and defines no steps of its own. Asking for the fingerprints
//! has its own steps in `application/support/asking_for_tournament_fingerprints.rs`. Beside them
//! are archiving tournaments' in `archiving_tournaments.rs` and restoring them in
//! `restoring_tournaments.rs`; adding players' in `adding_players.rs`; adding a manager's note in
//! `manager_notes.rs`; adding blocks' in `adding_blocks.rs`, with what every feature about adding a
//! competition shares in `adding_competitions.rs`; entering a player in a competition in
//! `entering_players.rs`, which finds the competition as correcting one does, in
//! `updating_competitions.rs`, the tournament asked about as `team_requests.rs` does, and a player
//! written as the scenario says as `changing_world_ranking_names.rs` does; and what every feature
//! about tournaments shares in `application/support/tournaments.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).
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
#[path = "../../support/adding_players.rs"]
#[allow(dead_code)]
mod adding_players;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/asking_for_tournament_fingerprints.rs"]
mod asking_for_tournament_fingerprints;
#[path = "../../support/changing_world_ranking_names.rs"]
#[allow(dead_code)]
mod changing_world_ranking_names;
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
#[path = "../../support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../support/restoring_tournaments.rs"]
#[allow(dead_code)]
mod restoring_tournaments;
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
            "/../../../specs/rust/application/operations/tournaments/tournament_fingerprints.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
