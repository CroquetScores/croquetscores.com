//! The steps of `signed_in_account.feature`, carried out against the application's finding of signed
//! in accounts over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Finding's
//! own steps are in `application/support/accounts/signing_in/finding_signed_in_accounts.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `signed_in_account.feature`, over Postgres, as every
/// steps file of the accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/signing_in/signed_in_account.feature",
    )
}
