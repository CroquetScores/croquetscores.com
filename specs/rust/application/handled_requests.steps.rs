// The steps of handled_requests.feature, carried out against the handled requests kept in Postgres. They are
// the steps of both the handled requests' feature and the Postgres record's, so they are together in
// infrastructure/support/claiming.rs, where each is defined once. Not a harness of cargo's: cucumber
// reads the feature and calls them, and there are no tests besides (AI.md section 1).
#[path = "../infrastructure/support/claiming.rs"]
mod claiming;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;

use claiming::Claiming;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Claiming::cucumber()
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
            "/../../../specs/rust/application/handled_requests.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
