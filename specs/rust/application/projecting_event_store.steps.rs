//! The steps of `projecting_event_store.feature`, carried out against the application's projecting
//! store in front of the Postgres event store. They are in the infrastructure crate's targets and
//! not the application's because the feature is written for any store and these run it against the
//! one the application keeps its events in, which only the infrastructure may name: the steps are
//! the application's, and what stands behind them the infrastructure's, and this puts the two
//! together. Not a harness of cargo's: cucumber reads the feature and calls them, and there are no
//! tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../infrastructure/support/postgres_projecting.rs"]
mod postgres_projecting;
#[path = "support/projecting.rs"]
mod projecting;

use cucumber::World;
use projecting::Appending;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Appending::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_mut()?
                        .downcast_mut::<postgres_projecting::Kept>()?
                        .database
                        .take()
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/projecting_event_store.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
