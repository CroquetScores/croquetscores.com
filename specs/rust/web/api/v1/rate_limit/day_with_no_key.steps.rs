//! A day's allowance for a caller with no key (`day_with_no_key.feature`). The TypeScript is
//! `specs/web/api/v1/rate-limit/dayWithNoKey.steps.ts`.
use cucumber::{given, when};

use crate::api_v1_api_of_apps::asked;
use crate::support::site::site_told;
use crate::support::world::WebWorld;

// The site is told a smaller day's allowance for a caller with no key, as a site that has the test
// control may be. Nothing sends a key, so every caller is counted by its address, which the
// machine the scenario runs on is trusted to say, as the site behind its proxy says it.
#[given(expr = "the API allows a caller with no key {int} requests a day")]
async fn the_api_allows_a_caller_with_no_key(world: &mut WebWorld, allowed: u32) {
    let allowed = (allowed + 1).to_string();
    world.base_url = site_told(&[("TEST_API_REQUESTS_A_DAY_WITH_NO_KEY", &allowed)])
        .await
        .base_url;
}

// The list of tournaments, which asks nothing of the caller but an address.
async fn ask(world: &mut WebWorld) {
    asked(world, "/api/v1/tournaments?year=2026", &[]).await;
}

#[given(expr = "the caller has asked {int} times")]
async fn the_caller_has_asked(world: &mut WebWorld, times: u32) {
    for _ in 0..times {
        ask(world).await;
    }
}

#[when("the caller asks")]
async fn the_caller_asks(world: &mut WebWorld) {
    ask(world).await;
}
