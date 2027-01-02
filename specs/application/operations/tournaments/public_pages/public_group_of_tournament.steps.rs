//! The steps of `public_group_of_tournament.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Reading a
//! group of a tournament's tests has its own steps in
//! `application/support/tournaments/public_pages/reading_public_group.rs`, its teams are read by
//! the team summary's steps in `reading_public_team_summary.rs`, and what every public page says of
//! its tournament is in `reading_tournament_pages.rs`, and counting the questions a page asks of
//! the database in `counting_questions.rs`. Beside them are adding tests' in `adding_tests.rs`,
//! with what every competition added shares in `adding_competitions.rs`, which `adding_blocks.rs`
//! stands beside; updating tests' in `updating_tests.rs`, with what every update shares in
//! `updating_competitions.rs`; adding teams' in `adding_teams.rs` and archiving them in
//! `archiving_teams.rs`, with `updating_teams.rs` beside them; adding a team's players' in
//! `adding_team_players.rs`, with `archiving_team_players.rs` and `adding_players.rs` beside them;
//! archiving competitions' in `archiving_competitions.rs`; archiving tournaments' in
//! `archiving_tournaments.rs`; the test described and the competition looked at, and playing and
//! archiving games, all directly, in `asking_games.rs`; starting commentaries and adding comments
//! in `commentaries.rs`; adding and editing manager notes in `manager_notes.rs`;
//! `identifying_api_keys.rs` and `making_api_keys.rs`, which no step here is taken from but which
//! the infrastructure's half is written against; what every request about a team shares in
//! `team_requests.rs`, and every request about a team's player in `team_player_requests.rs`; and
//! what every feature about tournaments shares in `application/support/tournaments.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `public_group_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/public_pages/public_group_of_tournament.feature",
    )
}
