//! The steps of `move_player.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Moving a tournament's player has its
//! own steps in `application/support/tournaments/its_players/moving_players.rs`; the way to move,
//! where a scenario writes it, is in `moving_teams.rs`, and the player asked about in
//! `entering_players.rs` and `changing_world_ranking_names.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `move_player.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_players/move_player.feature",
    )
}
