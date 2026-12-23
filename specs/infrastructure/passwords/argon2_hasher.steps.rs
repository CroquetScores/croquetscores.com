//! The steps of `passwords/argon2_hasher.feature`, carried out against the Argon2id password hasher:
//! the password hasher's, in `application/support/ports/accounts/hashing.rs`, and those the argon2
//! hasher adds, in `infrastructure/support/passwords/hashers.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::hashing;

use cucumber::World;
use hashing::Hashing;

/// What the runner carries out of these steps: `passwords/argon2_hasher.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/passwords/argon2_hasher.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. One
                // scenario at a time: a scenario that times a check can say nothing while other
                // scenarios hash beside it, taking the same processors.
                let writer = Hashing::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(1)
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
