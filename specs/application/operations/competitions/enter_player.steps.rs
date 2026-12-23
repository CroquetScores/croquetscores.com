//! The steps of `enter_player.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Entering a player has its own steps
//! in `application/support/competitions/entering_players.rs`, and finds the competition it asks
//! about as correcting one does, in `updating_competitions.rs`. Beside them are adding blocks' in
//! `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, and what every feature about adding a
//! competition shares in `adding_competitions.rs`; adding players' in `adding_players.rs`;
//! archiving competitions' in `archiving_competitions.rs`, and tournaments' in
//! `archiving_tournaments.rs`; the player asked about, written as the scenario says, in
//! `changing_world_ranking_names.rs`; the tournament asked about, in `team_requests.rs`; the
//! players archived and moved, the competition looked at and the games played, made through the
//! domain, in `asking_games.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `enter_player.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts("specs/application/operations/competitions/enter_player.feature")
}
