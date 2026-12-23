//! What stands behind "a fake of the world rankings": the reading of the players' lists, asking a
//! fake of the rankings' site on a port of its own. The steps that say what the fake's lists hold
//! and how it answers are the application's
//! (`specs/application/support/world_rankings/world_rankings.rs`). Included by the steps of every
//! feature about the world rankings, with or without a database.
use std::sync::Arc;
use std::time::Duration;

use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use croquetscores_infrastructure::world_rankings::website::WorldRankingWebsite;
use cucumber::given;

use crate::accounts::{Accounts, Rankings};
use crate::fake_world_rankings::FakeWorldRankings;
use crate::opaque::Opaque;

/// How long the scenarios' reading waits for the fake. Long enough that a fake answering at once
/// on the same machine is never too late, and short enough that a scenario about lateness is over
/// quickly.
pub const SCENARIOS_WAIT: Duration = Duration::from_secs(1);

/// Starts a fake of the world rankings' site, and reads the players' lists from it.
///
/// # Panics
///
/// Where no port on 127.0.0.1 can be listened on, or the HTTP client cannot be made.
#[given(expr = "a fake of the world rankings")]
async fn a_fake_of_the_world_rankings(world: &mut Accounts) {
    let fake = Arc::new(FakeWorldRankings::start().await);
    let website = WorldRankingWebsite::new(
        &fake.address_of(WorldRankingSport::AssociationCroquet),
        &fake.address_of(WorldRankingSport::GolfCroquet),
        SCENARIOS_WAIT,
    )
    .expect("a reading");
    world.world_rankings.lists = Some(Opaque(Arc::new(website)));
    world.world_rankings.rankings = Some(Opaque(fake as Arc<dyn Rankings>));
}
