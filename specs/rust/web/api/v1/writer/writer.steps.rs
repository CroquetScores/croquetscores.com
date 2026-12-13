//! What a key may change (`writer.feature`), made as its owner makes one. The TypeScript is
//! `specs/web/api/v1/writer/writer.steps.ts`.
use cucumber::given;

use crate::api_v1_tournament_tournament::make_key_limited_to;
use crate::support::world::WebWorld;

// Made for one tournament, by the year, the sport and the name of the tournament it is for, and
// able to write there as well as to read.
#[given(expr = "{string} has made a key limited to the tournament {string} that may write")]
async fn has_made_a_key_limited_to_the_tournament_that_may_write(
    world: &mut WebWorld,
    address: String,
    name: String,
) {
    make_key_limited_to(world, &address, &name, false).await;
}
