//! The steps of `change_email_address.feature`, carried out against the application's asking to
//! move an account, its moving and its asking what a link to move is worth over Postgres, beside
//! its registering. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Moving's
//! own steps are in `application/support/accounts/email_address/changing_email_address.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `change_email_address.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/email_address/change_email_address.feature",
    )
}
