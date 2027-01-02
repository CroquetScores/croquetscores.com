//! The steps of `public_rankings_of_tournament.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Reading a
//! tournament's rankings has its own steps in
//! `application/support/tournaments/public_pages/reading_public_rankings.rs`, kept as every public
//! page is in `reading_tournament_pages.rs`, and counting the questions a page asks of the database
//! in `counting_questions.rs`. Beside them are adding a tournament's players' in
//! `adding_players.rs`; changing a player's world ranking name in
//! `changing_world_ranking_names.rs`, and a team player's in
//! `changing_team_player_world_ranking_names.rs`; archiving competitions' in
//! `archiving_competitions.rs`; adding blocks' in `adding_blocks.rs`, knockouts' in
//! `adding_knockouts.rs`, losers knockouts' in `adding_losers_knockouts.rs` and Swisses' in
//! `adding_swisses.rs`, with what every competition added shares in `adding_competitions.rs`;
//! updating knockouts' in `updating_knockouts.rs`, with what every update shares in
//! `updating_competitions.rs`; adding tests' in `adding_tests.rs`; adding teams' in
//! `adding_teams.rs`, and archiving them in `archiving_teams.rs`; adding a team's players' in
//! `adding_team_players.rs`, and archiving them in `archiving_team_players.rs`; archiving
//! tournaments' in `archiving_tournaments.rs`; entering, moving, withdrawing and removing players,
//! carrying forward, and playing, withdrawing and archiving games, all directly, in
//! `asking_games.rs`; starting commentaries and adding comments in `commentaries.rs`; adding and
//! editing manager notes in `manager_notes.rs`; taking the kept events away in
//! `identifying_api_keys.rs`, which stands on the keys made in `making_api_keys.rs`; what every
//! request about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `public_rankings_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/public_pages/public_rankings_of_tournament.feature",
    )
}
