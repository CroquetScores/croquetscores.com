//! The steps of `send_confirmation_link_again.feature`, carried out against the application's
//! sending of the link again, and its confirming, over Postgres. They are in the infrastructure
//! crate's runner because they put the application's steps, in `application/support/`, in front of
//! what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Sending's own steps are in
//! `application/support/accounts/registering/sending_again.rs`, beside confirming's, since the link
//! sent is followed. Not a harness of cargo's: cucumber reads the feature and calls them, and there
//! are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `send_confirmation_link_again.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/registering/send_confirmation_link_again.feature",
    )
}
