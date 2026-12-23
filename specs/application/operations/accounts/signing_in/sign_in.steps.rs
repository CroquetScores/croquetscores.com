//! The steps of `sign_in.feature`, carried out against the application's signing in over Postgres.
//! They are in the infrastructure crate's runner because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Signing in's own steps are in
//! `application/support/accounts/signing_in/signing_in.rs`, and signing in with Google's, for
//! signings in of both kinds at once, beside them. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `sign_in.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/accounts/signing_in/sign_in.feature",
    )
}
