//! The steps of `password_hasher.feature`, carried out against the application's password hasher.
//! The steps are the application's, in `application/support/hashing.rs`, which the argon2 hasher's
//! and the imported hasher's features are held to as well; what stands behind them is the
//! infrastructure's, in `infrastructure/support/hashers.rs`; and this puts the two together. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../infrastructure/support/hashers.rs"]
mod hashers;
#[path = "../application/support/hashing.rs"]
mod hashing;
#[path = "../application/support/opaque.rs"]
#[allow(dead_code)]
mod opaque;

use cucumber::World;
use hashing::Hashing;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. One scenario at a time: a
    // scenario that times a check can say nothing while other scenarios hash beside it, taking
    // the same processors.
    Hashing::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(1)
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/password_hasher.feature"
        ))
        .await;
}
