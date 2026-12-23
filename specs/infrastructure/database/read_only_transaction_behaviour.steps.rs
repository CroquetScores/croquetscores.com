//! The steps of `read_only_transaction_behaviour.feature`, carried out against the transaction
//! behaviours over Postgres. They are the steps of both transaction behaviours' features, so they
//! are together in `infrastructure/support/postgres/transacting.rs`, where each is defined once.
//! Not a harness of cargo's: cucumber reads the feature and calls them, and there are no tests
//! besides (AI.md section 1).
use crate::transacting;

use cucumber::World;
use transacting::Transacting;

/// What the runner carries out of these steps: `read_only_transaction_behaviour.feature`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/database/read_only_transaction_behaviour.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database. A database is dropped once its scenario is
                // over, whether it passed or not.
                let writer = Transacting::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| world.database.take()) {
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
