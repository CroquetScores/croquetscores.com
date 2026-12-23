//! The steps of `change_name.feature`, carried out against the application's changing of names over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Changing's own steps are in
//! `application/support/accounts/profile/changing_name.rs`, beside those of registering,
//! confirming, sending the link again and signing in, for the accounts they keep, name and forget
//! and the answers they read. Not a harness of cargo's: cucumber reads the feature and calls them,
//! and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `change_name.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/profile/change_name.feature",
    )
}
