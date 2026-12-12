//! The steps of `postgres_event_store.feature`, carried out against the Postgres event store: the
//! event store's, in `application/support/event_stores.rs`, and those keeping events in Postgres
//! adds, in `infrastructure/support/postgres_event_stores.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../application/support/event_stores.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
mod event_stores;
#[path = "../application/support/opaque.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod opaque;
#[path = "support/postgres_event_stores.rs"]
mod postgres_event_stores;

use cucumber::World;
use event_stores::Stores;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Stores::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_mut()?
                        .downcast_mut::<postgres_event_stores::Kept>()?
                        .database
                        .take()
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/postgres_event_store.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
