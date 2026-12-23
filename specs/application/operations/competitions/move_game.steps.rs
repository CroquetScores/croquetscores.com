//! The steps of `move_game.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Moving a test's game has its own
//! steps in `application/support/competitions/moving_games.rs`, and the way to move, where a
//! scenario writes it, is moving a team's, in `moving_teams.rs`. Adding a game, and the games a
//! competition has, are `adding_games.rs`'s, archiving one `archiving_games.rs`'s, and the game a
//! request names `game_requests.rs`'s. Entering a player, who a competition has, and what it last
//! recorded, are entering a player's, in `entering_players.rs`, and whether it recorded anything
//! more is `competition_requests.rs`'s. The competition a request asks about is found as correcting
//! one finds it, in `updating_competitions.rs`. Beside them are adding blocks' in
//! `adding_blocks.rs`, tests' in `adding_tests.rs`, and how many matches a test is expected to have
//! in `asking_games.rs`; adding players' in `adding_players.rs`; adding teams' in `adding_teams.rs`
//! and their players' in `adding_team_players.rs`; archiving competitions' in
//! `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`; the tournament a
//! request asks about, in `team_requests.rs`, and the team players are added to, in
//! `team_player_requests.rs`; the rule broken, and whether any other is, in `registering.rs`; and
//! what every feature about tournaments shares, the tournament asked about among it, in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `move_game.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts("specs/application/operations/competitions/move_game.feature")
}
