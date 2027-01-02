//! The steps of `read_models/people_by_website.feature`, carried out against the read model over Postgres, with
//! the world of the tournaments read models, in
//! `infrastructure/support/read_models/held_tournaments.rs`, and steps of their own in
//! `infrastructure/support/read_models/kept_people.rs`, beside those of what is in a tournament in
//! `infrastructure/support/read_models/kept_contents.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::held_tournaments;

use cucumber::World;
use held_tournaments::HeldTournaments;

/// What the runner carries out of these steps: `read_models/people_by_website.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/people_by_website.feature",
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
                            let Some(world) = world else { return };
                            // A change left open holds a connection the database waits for
                            // before it is dropped, and is finished once nobody can say so.
                            world.people.changing.clear();
                            if let Some(database) =
                                world.standing.take().map(|standing| standing.database)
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
