//! The steps of `have_i_been_pwned_passwords.feature`, carried out against the Have I Been Pwned
//! check and a fake of the service: the breached password check's, in
//! `application/support/breach_checking.rs`, and those asking an outside service adds, in
//! `infrastructure/support/have_i_been_pwned.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "../application/support/breach_checking.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
mod breach_checking;
#[path = "support/fake_have_i_been_pwned.rs"]
mod fake_have_i_been_pwned;
#[path = "support/have_i_been_pwned.rs"]
mod have_i_been_pwned;
#[path = "../application/support/opaque.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod opaque;

use breach_checking::Checking;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    Checking::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/have_i_been_pwned_passwords.feature"
        ))
        .await;
}
