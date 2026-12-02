// The steps of change_password.feature, carried out against the application's changing of
// passwords over Postgres, beside its asking for a way back in and its setting of new passwords. In
// the infrastructure crate's targets for the reason registering's are. They share the world of what
// keeps accounts, in infrastructure/support/accounts.rs, and the steps of registering, confirming,
// sending the link again, signing in, asking for a way back in and setting a new password, for the
// accounts, the passwords and the links they make; changing's own are in
// infrastructure/support/changing_password.rs. Not a harness of cargo's: cucumber reads the feature
// and calls them, and there are no tests besides (AI.md section 1).
#[path = "../../../infrastructure/support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../../infrastructure/support/changing_password.rs"]
mod changing_password;
#[path = "../../../infrastructure/support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
#[path = "../../../infrastructure/support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../../infrastructure/support/resetting.rs"]
#[allow(dead_code)]
mod resetting;
#[path = "../../../infrastructure/support/sending_again.rs"]
#[allow(dead_code)]
mod sending_again;
#[path = "../../../infrastructure/support/setting_new_password.rs"]
#[allow(dead_code)]
mod setting_new_password;
#[path = "../../../infrastructure/support/signing_in.rs"]
#[allow(dead_code)]
mod signing_in;
#[path = "../../../infrastructure/support/signing_in_with_google.rs"]
#[allow(dead_code)]
mod signing_in_with_google;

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
            "/../../../specs/rust/application/operations/accounts/change_password.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
