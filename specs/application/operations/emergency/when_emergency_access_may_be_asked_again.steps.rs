//! The steps of `when_emergency_access_may_be_asked_again.feature`, carried out against the
//! application's finding out when emergency access may be asked for again over Postgres. They are
//! in the infrastructure crate's runner because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Its own steps are in
//! `application/support/emergency/asking_for_emergency_access.rs`, which the other feature about
//! emergency access shares. Not a harness of cargo's: cucumber reads the feature and calls them,
//! and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `when_emergency_access_may_be_asked_again.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/emergency/when_emergency_access_may_be_asked_again.feature",
    )
}
