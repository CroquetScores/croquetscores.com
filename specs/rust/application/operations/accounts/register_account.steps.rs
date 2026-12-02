// The steps of register_account.feature, carried out against the application's registering over
// Postgres. They are in the infrastructure crate's targets and not the application's because they
// stand registering up over the infrastructure, which only the infrastructure may name. They share
// the world of what keeps accounts, in infrastructure/support/accounts.rs, and registering's own
// steps are in infrastructure/support/registering.rs. Not a harness of cargo's: cucumber reads the
// feature and calls them, and there are no tests besides (AI.md section 1).
//
// The TypeScript feature's scenario that word that somebody tried carries a link to sign in is not
// here: the link is made by the web layer's email writer, which is not ported yet, and these steps
// write emails with a writer that records what it was asked.
#[path = "../../../infrastructure/support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/registering.rs"]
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
            "/../../../specs/rust/application/operations/accounts/register_account.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
