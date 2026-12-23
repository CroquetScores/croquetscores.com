//! The steps of `log_entries.feature`, carried out against the application's reading of the
//! server's log over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Reading's
//! own steps are in `application/support/logs/reading_the_log.rs`, and the entries it is given in
//! `kept_log.rs`. Not a harness of cargo's: cucumber reads the feature and calls them, and there
//! are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `log_entries.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts("specs/application/operations/logs/log_entries.feature")
}
