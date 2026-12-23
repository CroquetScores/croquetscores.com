//! The steps of `change_password.feature`, carried out against the application's changing of
//! passwords over Postgres, beside its asking for a way back in and its setting of new passwords.
//! They are in the infrastructure crate's runner because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Changing's own steps are in
//! `application/support/accounts/passwords/changing_password.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `change_password.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/passwords/change_password.feature",
    )
}
