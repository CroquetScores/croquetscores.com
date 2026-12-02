// The steps of what_a_confirmation_link_is_worth.feature, carried out against the application's
// registering and confirming over Postgres. In the infrastructure crate's targets for the reason
// registering's are. They share the world of what keeps accounts, in
// infrastructure/support/accounts.rs, and registering's steps, in
// infrastructure/support/registering.rs, since a link is taken out of what registering sent;
// confirming's own, asking among them, are in infrastructure/support/confirming.rs. Not a harness
// of cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
// section 1).
#[path = "../../../infrastructure/support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../../infrastructure/support/confirming.rs"]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/registering.rs"]
#[allow(dead_code)]
mod registering;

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
            "/../../../specs/rust/application/operations/accounts/what_a_confirmation_link_is_worth.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
