//! The steps of `world_ranking_website.feature`, carried out against the reading of the lists,
//! asking a fake of the rankings' site on a port of its own
//! (`infrastructure/support/world_ranking_site.rs`). The world and the steps are the application's,
//! which ask what reads the lists through the application's own trait
//! (`application/support/reading_world_ranking_lists.rs` and
//! `application/support/world_rankings.rs`). Not a harness of cargo's: cucumber reads the feature
//! and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "../application/support/accounts.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod accounts;
#[path = "support/fake_world_rankings.rs"]
mod fake_world_rankings;
#[path = "../application/support/opaque.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod opaque;
#[path = "../application/support/reading_world_ranking_lists.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
mod reading_world_ranking_lists;
#[path = "support/world_ranking_site.rs"]
mod world_ranking_site;
#[path = "../application/support/world_rankings.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
mod world_rankings;

use accounts::Accounts;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    Accounts::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/world_ranking_website.feature"
        ))
        .await;
}
