//! The steps of `read_only_transaction_behaviour.feature`, carried out against the transaction
//! behaviours over Postgres. They are the steps of both transaction behaviours' features, so they
//! are together in `infrastructure/support/transacting.rs`, where each is defined once. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/transacting.rs"]
mod transacting;

use cucumber::World;
use transacting::Transacting;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database. A database is dropped once its scenario is over, whether it passed or not.
    let writer = Transacting::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| world.database.take()) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/read_only_transaction_behaviour.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
