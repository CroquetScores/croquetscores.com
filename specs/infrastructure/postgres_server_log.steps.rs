//! The steps of `postgres_server_log.feature`, carried out against the logger, the stream that
//! copies what it writes into the database, and the log kept in Postgres, on a database of the
//! scenario's own. Not a harness of cargo's: cucumber reads the feature and calls them, and there
//! are no tests besides (AI.md section 1). The world and the steps are in `support/server_logs.rs`,
//! and the rows the scenarios put in the log in `support/server_log_rows.rs`.
use crate::server_logs;

use cucumber::World;
use server_logs::ServerLogs;

/// What the runner carries out of these steps: `postgres_server_log.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/postgres_server_log.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = ServerLogs::cucumber()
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
