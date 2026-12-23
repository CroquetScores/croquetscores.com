//! The steps of `breached_passwords.feature`, carried out against the Have I Been Pwned check and a
//! fake of the service. The steps are the application's, in
//! `application/support/ports/accounts/breach_checking.rs`, which Have I Been Pwned's feature is
//! held to as well; what stands behind them is the infrastructure's, in
//! `infrastructure/support/passwords/have_i_been_pwned.rs`; and this puts the two together. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).
use crate::breach_checking;

use breach_checking::Checking;
use cucumber::World;

/// What the runner carries out of these steps: `breached_passwords.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/application/ports/accounts/breached_passwords.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition, since a
                // scenario that quietly did nothing would read as one that passed.
                let writer = Checking::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
