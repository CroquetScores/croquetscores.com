//! The steps of `argon2_password_hasher.feature`, carried out against the Argon2id password hasher:
//! the password hasher's, in `application/support/hashing.rs`, and those the argon2 hasher adds, in
//! `infrastructure/support/hashers.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "support/hashers.rs"]
mod hashers;
#[path = "../application/support/hashing.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
mod hashing;
#[path = "../application/support/opaque.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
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
            "/../../../specs/rust/infrastructure/argon2_password_hasher.feature"
        ))
        .await;
}
