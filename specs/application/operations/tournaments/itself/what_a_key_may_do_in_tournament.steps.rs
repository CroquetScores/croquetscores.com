//! The steps of `what_a_key_may_do_in_tournament.feature`, carried out against the application's
//! tournaments and keys over Postgres. They are in the infrastructure crate's runner because they
//! put the application's steps, in `application/support/`, in front of what the infrastructure
//! stands up behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking what
//! a key may do's own steps are in
//! `application/support/tournaments/itself/asking_what_a_key_may_do.rs`, making and revoking keys'
//! in `application/support/accounts/api_keys/making_api_keys.rs`, and those every feature about
//! tournaments shares in `application/support/tournaments.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `what_a_key_may_do_in_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/what_a_key_may_do_in_tournament.feature",
    )
}
