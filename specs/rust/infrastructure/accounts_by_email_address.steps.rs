//! The steps of `accounts_by_email_address.feature`, carried out against the Postgres event store
//! sealing account events, the account keys, the email queue and the accounts found by their
//! address. They are the steps of all of those features, so they are together in
//! `infrastructure/support/accounts.rs`, where each is defined once, over what keeps the accounts,
//! in `infrastructure/support/kept_accounts.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;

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
                if let Some(database) =
                    world.and_then(|world| world.postgres.take().map(|kept| kept.0.database))
                {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/accounts_by_email_address.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
