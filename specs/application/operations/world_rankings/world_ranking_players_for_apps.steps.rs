//! The steps of `world_ranking_players_for_apps.feature`, carried out against the application's
//! accounts over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs` and beside it, which only
//! the infrastructure may name; this puts the two together and defines no steps of its own. The
//! asking's own steps are in
//! `application/support/world_rankings/listing_world_ranking_players_for_apps.rs`, the players are
//! put in by those of finding them by name, in
//! `application/support/world_rankings/finding_world_ranking_players.rs`, and those every feature
//! about the world rankings shares are in `application/support/world_rankings/world_rankings.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls them, and there are no tests
//! besides (`AI.md` section 1).

/// What the runner carries out of these steps: `world_ranking_players_for_apps.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/world_rankings/world_ranking_players_for_apps.feature",
    )
}
