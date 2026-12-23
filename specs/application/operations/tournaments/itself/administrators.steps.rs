//! The steps of `administrators.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Giving an account a role and taking
//! it away, the moment, and what was refused are `application/support/accounts.rs`'s, and having an
//! account confirmed `registering.rs`'s. What an administrator asks is each operation's own:
//! archiving the tournament `archiving_tournaments.rs`'s, with what it recorded in
//! `tournaments.rs`; listing its managers `listing_managers.rs`'s; listing a competition's games
//! `listing_games.rs`'s, its players `listing_competition_players.rs`'s, which counts carry
//! forwards as `changing_carry_forwards.rs` names them, and a test's players
//! `listing_test_players.rs`'s; and adding a game `adding_games.rs`'s. A competition's player as it
//! keeps them is `competition_requests.rs`'s. Beside them are creating tournaments' and what every
//! feature about tournaments shares in `tournaments.rs`; adding blocks' in `adding_blocks.rs` and
//! tests' in `adding_tests.rs`, with what every competition added shares in
//! `adding_competitions.rs`; adding a tournament's players' in `adding_players.rs`; adding teams'
//! in `adding_teams.rs`, and their players' in `adding_team_players.rs`; entering players in
//! `entering_players.rs`; the competition a request asks about in `updating_competitions.rs`; and
//! what every request about a team shares in `team_requests.rs`, and every request about a team's
//! player in `team_player_requests.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `administrators.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/administrators.feature",
    )
}
