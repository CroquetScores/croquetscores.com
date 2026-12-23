//! The steps of `sessions.feature`, carried out against the sessions kept in Postgres. The steps
//! are the application's, in `application/support/ports/accounts/keeping_sessions.rs`; what stands
//! behind them is the infrastructure's, in `infrastructure/support/postgres/postgres_sessions.rs`;
//! and this puts the two together. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (`AI.md` section 1).
use crate::database;
use crate::keeping_sessions;

use cucumber::World;
use keeping_sessions::KeepingSessions;

/// What the runner carries out of these steps: `sessions.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/application/ports/accounts/sessions.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition, since a
                // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
                // own database, as making and dropping them is mostly waiting on the disk. A database is
                // dropped once its scenario is over, whether it passed or not.
                let writer = KeepingSessions::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| {
                                world
                                    .behind
                                    .0
                                    .take()?
                                    .downcast::<database::ScenarioDatabase>()
                                    .ok()
                                    .map(|database| *database)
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
