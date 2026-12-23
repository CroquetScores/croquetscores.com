//! The steps of `add_game.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Adding a game has its own steps in
//! `application/support/competitions/adding_games.rs`, and whether the competition has any games
//! left is read as removing a player reads it, in `removing_competition_players.rs`. Entering a
//! player, and who a competition has and in what order, are entering a player's, in
//! `entering_players.rs`; withdrawing one is `withdrawing_competition_players.rs`'s. The
//! competition a request asks about is found as correcting one finds it, in
//! `updating_competitions.rs`, and what it last recorded as entering a player reads it. Beside them
//! are adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, losers knockouts'
//! in `adding_losers_knockouts.rs`, tests' in `adding_tests.rs`, and what every feature about
//! adding a competition shares, the rule broken among it, in `adding_competitions.rs`; adding
//! players' in `adding_players.rs` and archiving them in `archiving_players.rs`; adding teams' in
//! `adding_teams.rs`, their players' in `adding_team_players.rs` and archiving one in
//! `archiving_team_players.rs`; archiving competitions' in `archiving_competitions.rs`, and
//! tournaments' in `archiving_tournaments.rs`; the team and the player a request names, in
//! `team_requests.rs` and `team_player_requests.rs`; and what every feature about tournaments
//! shares, the tournament asked about and whether anything more is recorded of it among it, in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `add_game.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts("specs/application/operations/competitions/add_game.feature")
}
