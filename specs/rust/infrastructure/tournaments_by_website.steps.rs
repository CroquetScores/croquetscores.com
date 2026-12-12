//! The steps of `tournaments_by_website.feature`, carried out against the read model over Postgres,
//! with a world of its own, in `infrastructure/support/held_tournaments.rs`, and the steps of a
//! competition's games, in `infrastructure/support/kept_games.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/held_tournaments.rs"]
mod held_tournaments;
#[path = "support/kept_games.rs"]
mod kept_games;

use cucumber::{World, given};
use held_tournaments::HeldTournaments;

/// The read model asked, with the games of each competition kept beside it, since which tournaments
/// were played lately is asked of them.
///
/// # Panics
///
/// Where the scenario's database cannot be reached, or the template it is copied from cannot be
/// made, as `HeldTournaments::standing` says.
#[given(expr = "the tournaments by website read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.games.keeping = true;
    world.standing().await;
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = HeldTournaments::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world
                    .and_then(|world| world.standing.take())
                    .map(|standing| standing.database)
                {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/tournaments_by_website.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
