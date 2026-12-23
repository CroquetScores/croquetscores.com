//! The steps of `reverse_game_withdrawal.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Reversing a
//! game's withdrawal has its own steps in
//! `application/support/competitions/reversing_game_withdrawals.rs`, withdrawing one, and whether
//! it is withdrawn, `withdrawing_games.rs`'s, archiving one `archiving_games.rs`'s, withdrawing a
//! player `withdrawing_competition_players.rs`'s, the game a request names `game_requests.rs`'s,
//! and adding one, the games a competition has among it, `adding_games.rs`'s. Entering a player,
//! who a competition has, and what it last recorded, are entering a player's, in
//! `entering_players.rs`, and whether it recorded anything more is `competition_requests.rs`'s. The
//! competition a request asks about is found as correcting one finds it, in
//! `updating_competitions.rs`. Beside them are adding blocks' in `adding_blocks.rs`, knockouts' in
//! `adding_knockouts.rs`, and what every feature about adding a competition shares, the rule broken
//! among it, in `adding_competitions.rs`; adding players' in `adding_players.rs`; archiving
//! competitions' in `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`;
//! and what every feature about tournaments shares, whether anything more is recorded of it among
//! it, in `application/support/tournaments.rs`, and the tournament asked about, in
//! `team_requests.rs`. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `reverse_game_withdrawal.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/competitions/reverse_game_withdrawal.feature",
    )
}
