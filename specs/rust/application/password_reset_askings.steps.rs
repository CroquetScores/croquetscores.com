//! The steps of `password_reset_askings.feature`, carried out against the askings kept in Postgres.
//! The steps are the application's, in `application/support/counting_askings.rs`; what stands
//! behind them is the infrastructure's, in `infrastructure/support/postgres_askings.rs`; and this
//! puts the two together. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../application/support/counting_askings.rs"]
mod counting_askings;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../application/support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../infrastructure/support/postgres_askings.rs"]
mod postgres_askings;

use counting_askings::Asking;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Asking::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_mut()?
                        .downcast_mut::<postgres_askings::Kept>()?
                        .take_database()
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/password_reset_askings.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
