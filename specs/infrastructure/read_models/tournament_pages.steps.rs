//! The steps of `read_models/tournament_pages.feature`, carried out against the read model over Postgres, with
//! the world of the tournaments read models, in
//! `infrastructure/support/read_models/held_tournaments.rs`, the steps of what is in a tournament,
//! in `infrastructure/support/read_models/kept_contents.rs` and
//! `infrastructure/support/read_models/in_tournaments.rs`, those of a competition's players and
//! games, in `infrastructure/support/read_models/kept_games.rs`, and steps of their own in
//! `infrastructure/support/read_models/of_pages.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
use crate::held_tournaments;

use cucumber::World;
use held_tournaments::HeldTournaments;

/// What the runner carries out of these steps: `read_models/tournament_pages.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/tournament_pages.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = HeldTournaments::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world
                                .and_then(|world| world.standing.take())
                                .map(|standing| standing.database)
                            {
                                database.discard().await;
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
