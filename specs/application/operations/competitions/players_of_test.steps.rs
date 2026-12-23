//! The steps of `players_of_test.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Listing a test's players has its own
//! steps in `application/support/competitions/listing_test_players.rs`. The test a request asks
//! about is found as correcting a competition finds it, in `updating_competitions.rs`. Beside them
//! are adding tests' in `adding_tests.rs`, blocks' in `adding_blocks.rs`, and what every feature
//! about adding a competition shares in `adding_competitions.rs`; adding teams' in
//! `adding_teams.rs` and their players' in `adding_team_players.rs`; moving a team's player, in
//! `moving_team_players.rs`, with the way to move written as moving a team writes it, in
//! `moving_teams.rs`; archiving one, in `archiving_team_players.rs`; archiving competitions' in
//! `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`; the team and the
//! player a request names, in `team_requests.rs` and `team_player_requests.rs`; and what every
//! feature about tournaments shares, the tournament asked about among it, in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `players_of_test.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/competitions/players_of_test.feature",
    )
}
