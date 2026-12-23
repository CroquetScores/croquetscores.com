//! The steps of `games_for_apps.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Asking for the games of a
//! competition for apps has its own steps in
//! `application/support/tournaments/for_apps/asking_for_games_for_apps.rs`, which finds a game by
//! its place as `reading_tournament_pages.rs` does. Beside them are having an account confirmed in
//! `registering.rs`; the moment and what was refused in `application/support/accounts.rs`; adding a
//! tournament's players' in `adding_players.rs`; adding blocks' in `adding_blocks.rs`, knockouts'
//! in `adding_knockouts.rs` and Swisses' in `adding_swisses.rs`, with what every competition added
//! shares in `adding_competitions.rs`; adding tests' in `adding_tests.rs`; adding teams' in
//! `adding_teams.rs`, and their players' in `adding_team_players.rs`; archiving tournaments' in
//! `archiving_tournaments.rs`; choosing the competition looked at, saying how many matches a test
//! is expected to have and what each is the best of, entering players, playing, withdrawing and
//! archiving games, withdrawing players, archiving competitions and renaming a tournament's
//! players, all directly, in `asking_games.rs`; taking the kept events away in
//! `identifying_api_keys.rs`, which stands on the keys made in `making_api_keys.rs`; what every
//! request about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `games_for_apps.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/for_apps/games_for_apps.feature",
    )
}
