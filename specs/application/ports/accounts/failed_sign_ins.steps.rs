//! The steps of `failed_sign_ins.feature`, carried out against the attempts kept in Postgres. The
//! steps are the application's, in `application/support/ports/accounts/counting_sign_ins.rs`; what
//! stands behind them is the infrastructure's, in
//! `infrastructure/support/postgres/postgres_failed_sign_ins.rs`; and this puts the two together.
//! Not a harness of cargo's: cucumber reads the feature and calls them, and there are no tests
//! besides (`AI.md` section 1).
use crate::counting_sign_ins;
use crate::postgres_failed_sign_ins;

use counting_sign_ins::Counting;
use cucumber::World;

/// What the runner carries out of these steps: `failed_sign_ins.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/application/ports/accounts/failed_sign_ins.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition, since a
                // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
                // own database, as making and dropping them is mostly waiting on the disk. A database is
                // dropped once its scenario is over, whether it passed or not.
                let writer = Counting::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| {
                                world
                                    .behind
                                    .0
                                    .as_mut()?
                                    .downcast_mut::<postgres_failed_sign_ins::Kept>()?
                                    .database
                                    .take()
                            }) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
