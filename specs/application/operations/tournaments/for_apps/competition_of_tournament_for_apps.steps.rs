//! The steps of `competition_of_tournament_for_apps.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking for
//! a competition as an app is told of it has its own steps in
//! `application/support/tournaments/for_apps/asking_for_competitions_for_apps.rs`. Beside them are
//! adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, Swisses' in
//! `adding_swisses.rs`, teams' in `adding_teams.rs` and tests' in `adding_tests.rs`, and what every
//! feature about adding a competition shares in `adding_competitions.rs`; archiving competitions'
//! in `archiving_competitions.rs` and restoring them in `restoring_competitions.rs`; the
//! competition the scenario looks at and the tournament asked about by its name, in
//! `asking_games.rs`; a competition asked about that the tournament does not have, or written as
//! the scenario says, in `updating_competitions.rs`; and what every feature about tournaments
//! shares, archiving the tournament looked at among it, in `application/support/tournaments.rs`.
//! The rest are what those stand on. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `competition_of_tournament_for_apps.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/for_apps/competition_of_tournament_for_apps.feature",
    )
}
