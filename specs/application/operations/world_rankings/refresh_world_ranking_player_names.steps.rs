//! The steps of `refresh_world_ranking_player_names.feature`, carried out against the application's
//! accounts over Postgres, with a fake of the world rankings' site in place of the real one. They
//! are in the infrastructure crate's runner because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs` and beside it, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. The
//! refresh's own steps are in
//! `application/support/world_rankings/refreshing_world_ranking_player_names.rs`, those it shares
//! with the import in `application/support/world_rankings/importing_world_ranking_players.rs`, and
//! those every feature about the world rankings shares in
//! `application/support/world_rankings/world_rankings.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `refresh_world_ranking_player_names.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/world_rankings/refresh_world_ranking_player_names.feature",
    )
}
