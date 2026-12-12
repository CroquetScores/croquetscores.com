//! The steps of `tournaments_by_address.feature`, carried out against the read model over Postgres,
//! with a world of its own, in `infrastructure/support/by_address.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/by_address.rs"]
mod by_address;
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;

use by_address::Addresses;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Addresses::cucumber()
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
            "/../../../specs/rust/infrastructure/tournaments_by_address.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
