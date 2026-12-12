//! The steps of `validation_behaviour.feature`, which are the steps every feature of what a request
//! passes through is written with, so they are together in `support/requests.rs`, where each is
//! defined once. Not a harness of cargo's: cucumber reads the feature and calls them, and there are
//! no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "support/examples.rs"]
#[allow(dead_code)]
mod examples;
#[path = "support/requests.rs"]
#[allow(dead_code)]
mod requests;

use cucumber::World;
use requests::Requests;

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Requests::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/application/validation_behaviour.feature"
    )));
}
