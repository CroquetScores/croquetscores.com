//! The steps of `what_a_forgetting_link_is_worth.feature`, carried out against the application's
//! forgetting of accounts over Postgres. They are in the infrastructure crate's runner because
//! they put the application's steps, in `application/support/`, in front of what the infrastructure
//! stands up behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking's
//! own steps are among forgetting's, in `application/support/accounts/forgetting/forgetting.rs`,
//! and what came back is read by confirming's, in
//! `application/support/accounts/registering/confirming.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `what_a_forgetting_link_is_worth.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/forgetting/what_a_forgetting_link_is_worth.feature",
    )
}
