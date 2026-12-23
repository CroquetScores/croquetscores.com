//! The steps of `read_models/tournaments_by_account.feature`, carried out against the read model over Postgres,
//! in the world of the tournaments the read models hold, in
//! `infrastructure/support/read_models/held_tournaments.rs`, whose steps say what a tournament is
//! and what is done to it, with those of who has a part in it in
//! `infrastructure/support/read_models/parts_in_tournaments.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::held_tournaments;

use cucumber::World;
use held_tournaments::HeldTournaments;

/// What the runner carries out of these steps: `read_models/tournaments_by_account.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/tournaments_by_account.feature",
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
