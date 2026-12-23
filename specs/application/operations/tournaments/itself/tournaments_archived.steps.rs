//! The steps of `tournaments_archived.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Asking for the archived tournaments
//! has its own steps in
//! `application/support/tournaments/itself/asking_for_archived_tournaments.rs`, and what the page
//! says besides its tournaments is said in those of a year's tournaments for an app, in
//! `listing_tournaments_for_apps.rs`; tournaments are archived by the steps of
//! `archiving_tournaments.rs` and restored by those of `restoring_tournaments.rs`, and those every
//! feature about tournaments shares are in `tournaments.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `tournaments_archived.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/tournaments_archived.feature",
    )
}
