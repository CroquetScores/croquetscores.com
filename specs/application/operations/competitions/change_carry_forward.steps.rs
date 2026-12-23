//! The steps of `change_carry_forward.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Changing what a competition's player
//! carries forward has its own steps in
//! `application/support/competitions/changing_carry_forwards.rs`; withdrawing one, in
//! `withdrawing_competition_players.rs`; entering a player, and who a competition has and in what
//! order, are entering a player's, in `entering_players.rs`; and the competition a request asks
//! about is found as correcting one finds it, in `updating_competitions.rs`. The player named, and
//! whether the competition recorded anything more, are found as every request about a competition's
//! player finds them, in `competition_requests.rs`, and what the competition last recorded is read
//! as entering a player reads it, in `entering_players.rs`. Beside them are adding blocks' in
//! `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, and what every feature about adding a
//! competition shares, the rule broken among it, in `adding_competitions.rs`; adding players' in
//! `adding_players.rs`; archiving competitions' in `archiving_competitions.rs`, and tournaments' in
//! `archiving_tournaments.rs`; the tournament a request names, in `team_requests.rs`; and what
//! every feature about tournaments shares, the tournament asked about and whether anything more is
//! recorded of it among it, in `application/support/tournaments.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `change_carry_forward.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/competitions/change_carry_forward.feature",
    )
}
