//! The steps of `api_keys_of_every_account.feature`, carried out against the application's listing
//! of every account's keys over Postgres. They are in the infrastructure crate's runner because
//! they put the application's steps, in `application/support/`, in front of what the infrastructure
//! stands up behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Listing's
//! own steps are among making's, in `application/support/accounts/api_keys/making_api_keys.rs`. Not
//! a harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `api_keys_of_every_account.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/api_keys/api_keys_of_every_account.feature",
    )
}
