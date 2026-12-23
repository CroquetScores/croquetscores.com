//! The steps of `register_account.feature`, carried out against the application's registering over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Registering's own steps are in
//! `application/support/accounts/registering/registering.rs`, and asking for a way back in's are in
//! `application/support/accounts/passwords/resetting.rs`, for the scenario whose registration
//! carries an asking's request id. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (`AI.md` section 1).
//!
//! That word that somebody tried carries a link to sign in is not said here: the link is made by
//! the web layer's email writer (`email_writer.feature`), and these steps write emails with a
//! writer that records what it was asked.

/// What the runner carries out of these steps: `register_account.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/registering/register_account.feature",
    )
}
