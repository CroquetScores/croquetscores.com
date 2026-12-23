//! The steps of `competitions_of_tournament.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Listing a
//! tournament's competitions has its own steps in
//! `application/support/tournaments/its_competitions/listing_competitions.rs`. Beside them are
//! adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, losers knockouts' in
//! `adding_losers_knockouts.rs`, Swisses' in `adding_swisses.rs`, and tests' in `adding_tests.rs`,
//! and what every feature about adding a competition shares in `adding_competitions.rs`; archiving
//! competitions' in `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`;
//! moving competitions' in `moving_competitions.rs`, which writes the way to move as moving teams'
//! does, in `moving_teams.rs`, and finds the competition it asks about as correcting one does, in
//! `updating_competitions.rs`; the teams, their players and the games made through the domain, in
//! `asking_games.rs`; the tournament a request asks about, in `team_requests.rs`; and what every
//! feature about tournaments shares in `application/support/tournaments.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (`AI.md`
//! section 1).

/// What the runner carries out of these steps: `competitions_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_competitions/competitions_of_tournament.feature",
    )
}
