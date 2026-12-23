//! The steps of `journal_server_log.feature`, carried out against the logger and the reader of the
//! journal, over a journal of the scenario's own that the stand-in for `journalctl` answers. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1). The world and the steps are in `support/logs/server_logs.rs`, and the journal
//! in `support/logs/stand_in_journal.rs`.
use crate::server_logs;

use cucumber::World;
use server_logs::ServerLogs;

/// What the runner carries out of these steps: `journal_server_log.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/logs/journal_server_log.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Each
                // scenario has a journal of its own, removed with its world, so they need not wait
                // on each other.
                let writer = ServerLogs::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
