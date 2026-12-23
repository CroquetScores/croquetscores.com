//! The steps of `read_models/accounts_by_email_address.feature`, carried out against the Postgres event store
//! sealing account events, the account keys, the email queue and the accounts found by their
//! address. They are the steps of all of those features, so they are together in
//! `infrastructure/support/postgres/keeping_accounts.rs`, where each is defined once, over what
//! keeps the accounts, in `infrastructure/support/postgres/kept_accounts.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
//! section 1).
use crate::keeping_accounts;

use cucumber::World;
use keeping_accounts::KeepingAccounts;

/// What the runner carries out of these steps: `read_models/accounts_by_email_address.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/accounts_by_email_address.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = KeepingAccounts::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world
                                .and_then(|world| world.postgres.take().map(|kept| kept.0.database))
                            {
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
