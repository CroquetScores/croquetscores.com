//! The steps of `add_test.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Adding a test has its own steps in
//! `application/support/tournaments/its_competitions/adding_tests.rs`, and shares what every
//! feature about adding a competition shares in `adding_competitions.rs`. Beside them are adding
//! teams' in `adding_teams.rs`, and archiving them in `archiving_teams.rs`; archiving tournaments'
//! in `archiving_tournaments.rs`; the team and the tournament a request asks about, in
//! `team_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `add_test.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_competitions/add_test.feature",
    )
}
