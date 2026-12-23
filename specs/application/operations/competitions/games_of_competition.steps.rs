//! The steps of `games_of_competition.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Listing a competition's games has
//! its own steps in `application/support/competitions/listing_games.rs`. Adding a game is
//! `adding_games.rs`'s, archiving one `archiving_games.rs`'s, withdrawing one
//! `withdrawing_games.rs`'s, withdrawing a player `withdrawing_competition_players.rs`'s, and the
//! game a request names `game_requests.rs`'s. Entering a player is `entering_players.rs`'s, and the
//! player a request names is found as every request about a competition's player finds them, in
//! `competition_requests.rs`. The competition a request asks about is found as correcting one finds
//! it, in `updating_competitions.rs`. Beside them are adding blocks' in `adding_blocks.rs`,
//! knockouts' in `adding_knockouts.rs`, tests' in `adding_tests.rs`, and what every feature about
//! adding a competition shares, an Advantage competition among it, in `adding_competitions.rs`;
//! adding players' in `adding_players.rs`; adding teams' in `adding_teams.rs`, their players' in
//! `adding_team_players.rs`, and correcting one in `updating_team_players.rs`; archiving
//! competitions' in `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`;
//! the tournament a request asks about, and a team by its name, in `team_requests.rs`, and the team
//! looked at in `team_player_requests.rs`; and what every feature about tournaments shares, the
//! tournament asked about among it, in `application/support/tournaments.rs`. A tournament's player
//! is renamed in the tournament as it is kept, in `asking_games.rs`, rather than as a manager
//! updates them, since `updating_players.rs` and `updating_team_players.rs` both say "the update
//! calls the player" and only one can be included. The accounts the scenarios sign in to are
//! registered, confirmed, taken hold of and forgotten as every feature about accounts does it, in
//! `registering.rs`, `confirming.rs`, `sending_again.rs`, `signing_in.rs` and
//! `signing_in_with_google.rs`, with what stands behind them in `database.rs`, `kept_accounts.rs`,
//! `imported_passwords.rs` and `opaque.rs`. Not a harness of cargo's: cucumber reads the feature
//! and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `games_of_competition.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/competitions/games_of_competition.feature",
    )
}
