// The steps of send_confirmation_link_again.feature, carried out against the application's
// sending of the link again, and its confirming, over Postgres. In the infrastructure crate's
// targets for the reason registering's are. They share the world of what keeps accounts, in
// infrastructure/support/accounts.rs, registering's steps, in infrastructure/support/registering.rs,
// and confirming's, in infrastructure/support/confirming.rs, since the link sent is followed;
// sending's own are in infrastructure/support/sending_again.rs. Not a harness of cargo's: cucumber
// reads the feature and calls them, and there are no tests besides (AI.md section 1).
#[path = "../../../infrastructure/support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../../infrastructure/support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../../infrastructure/support/sending_again.rs"]
mod sending_again;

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
                if let Some(database) = world.and_then(|world| world.database.take()) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/operations/accounts/send_confirmation_link_again.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
