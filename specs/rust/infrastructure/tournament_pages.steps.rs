//! The steps of `tournament_pages.feature`, carried out against the read model over Postgres, with
//! the world of the tournaments read models, in `infrastructure/support/held_tournaments.rs`, the
//! steps of what is in a tournament, in `infrastructure/support/kept_contents.rs` and
//! `infrastructure/support/in_tournaments.rs`, those of a competition's players and games, in
//! `infrastructure/support/kept_games.rs`, and steps of their own in
//! `infrastructure/support/of_pages.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/held_tournaments.rs"]
mod held_tournaments;
#[path = "support/in_tournaments.rs"]
mod in_tournaments;
#[path = "support/kept_contents.rs"]
mod kept_contents;
#[path = "support/kept_games.rs"]
mod kept_games;
#[path = "support/of_pages.rs"]
mod of_pages;

use cucumber::World;
use held_tournaments::HeldTournaments;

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
            "/../../../specs/rust/infrastructure/tournament_pages.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
