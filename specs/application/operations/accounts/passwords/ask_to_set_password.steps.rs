//! The steps of `ask_to_set_password.feature`, carried out against the application's asking to set
//! a password over Postgres, beside its setting of new passwords for the link it sends. They are in
//! the infrastructure crate's runner because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Asking's own steps are in
//! `application/support/accounts/passwords/asking_to_set_password.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `ask_to_set_password.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/passwords/ask_to_set_password.feature",
    )
}
