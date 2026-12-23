//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: the read models made
//! again.

use croquetscores_application::mediator::failure::Failure;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::read_models::rebuild::{ReadModelsRebuild, Rebuilding};
use cucumber::{given, when};
use std::sync::Arc;

use super::made::read;
use super::{KEY, Rebuild, Telling, Told};

/// Makes every read model again, keeping what the rebuild answered and was told.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
/// `ReadModelsRebuild::rebuild` and `Telling`'s methods do, which is never in practice.
#[when(expr = "every read model is made again")]
pub(super) async fn made_again(world: &mut Rebuild) {
    let unit_of_work = world.unit_of_work().await;
    let mut rebuild = ReadModelsRebuild::new(
        Arc::clone(&unit_of_work),
        Rebuild::store(&unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(KEY)),
        KEY,
    );
    if let Some(streams) = world.analysing_every {
        rebuild = rebuild.analysing_every(streams);
    }
    let mut telling = Telling {
        unit_of_work,
        stray: world.stray.clone(),
        told: Told::default(),
    };
    let outcome: Result<u64, Failure> = rebuild.rebuild(&mut telling).await;
    let sending_failed = telling.told.sending_failed.clone();
    world.outcome =
        Some(outcome.map_err(|failure| sending_failed.unwrap_or_else(|| failure.to_string())));
    world.told = telling.told;
}

/// Makes every read model again, as a scenario stands on rather than asks about.
///
/// # Panics
///
/// As `made_again` does, and where the rebuild failed.
#[given(expr = "every read model has been made again")]
async fn made_before(world: &mut Rebuild) {
    made_again(world).await;
    read(world);
}
