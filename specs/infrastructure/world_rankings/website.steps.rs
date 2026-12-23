//! The steps of `world_rankings/website.feature`, carried out against the reading of the lists,
//! asking a fake of the rankings' site on a port of its own
//! (`infrastructure/support/world_rankings/world_ranking_site.rs`). The world and the steps are the
//! application's, which ask what reads the lists through the application's own trait
//! (`application/support/world_rankings/reading_world_ranking_lists.rs` and
//! `application/support/world_rankings/world_rankings.rs`). Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::accounts;

use accounts::Accounts;
use cucumber::World;

/// What the runner carries out of these steps: `world_rankings/website.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/world_rankings/website.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = Accounts::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
