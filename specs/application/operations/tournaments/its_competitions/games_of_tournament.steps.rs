//! The steps of `games_of_tournament.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Reading a tournament's games has its
//! own steps in `application/support/tournaments/its_competitions/reading_public_games.rs`, and
//! what every public page says of its tournament is in `reading_tournament_pages.rs`, and counting
//! the questions a page asks of the database in `counting_questions.rs`. Beside them are having an
//! account confirmed in `registering.rs`; the moment and what was refused in
//! `application/support/accounts.rs`; adding a tournament's players', and saying what the player
//! added is to represent, their handicap and their flag, in `adding_players.rs`; adding blocks' in
//! `adding_blocks.rs`, knockouts' in `adding_knockouts.rs` and Swisses' in `adding_swisses.rs`,
//! with what every competition added shares in `adding_competitions.rs`; adding tests' in
//! `adding_tests.rs`; adding teams' in `adding_teams.rs`, and their players' in
//! `adding_team_players.rs`; archiving tournaments' in `archiving_tournaments.rs`, and restoring
//! them in `restoring_tournaments.rs`; choosing the competition looked at, saying how many matches
//! a test is expected to have, entering players, playing, correcting, withdrawing and archiving
//! games, archiving competitions, and archiving and renaming a tournament's players, all directly,
//! in `asking_games.rs`; starting commentaries and adding comments in `commentaries.rs`; adding and
//! editing manager notes in `manager_notes.rs`; taking the kept events away in
//! `identifying_api_keys.rs`, which stands on the keys made in `making_api_keys.rs`; what every
//! request about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `games_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_competitions/games_of_tournament.feature",
    )
}
