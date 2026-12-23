//! The steps of `postgres/world_ranking_players.feature`, carried out against the players kept in
//! Postgres, with a world of its own, in
//! `infrastructure/support/world_rankings/world_ranking_players.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::world_ranking_players;

use cucumber::World;
use world_ranking_players::Players;

/// What the runner carries out of these steps: `postgres/world_ranking_players.feature`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/postgres/world_ranking_players.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = Players::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(world) = world {
                                world.finish().await;
                                if let Some(standing) = world.standing.take() {
                                    standing.database.discard().await;
                                }
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
