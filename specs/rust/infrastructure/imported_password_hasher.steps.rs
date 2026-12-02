// The steps of imported_password_hasher.feature, carried out against the application's password
// hasher. They are the steps of the password hasher's features, so they are together in
// infrastructure/support/hashing.rs, where each is defined once. Not a harness of cargo's: cucumber
// reads the feature and calls them, and there are no tests besides (AI.md section 1).
#[path = "support/hashing.rs"]
mod hashing;

use cucumber::World;
use hashing::Hashing;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. One scenario at a time, as
    // the other hashing features are run.
    Hashing::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(1)
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/imported_password_hasher.feature"
        ))
        .await;
}
