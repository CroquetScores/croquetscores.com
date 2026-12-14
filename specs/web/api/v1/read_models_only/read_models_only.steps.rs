//! What a scenario says to hold the API to the read models: that it may not read the events, told
//! to the site through its control. What the API is then asked is said by the steps of each
//! endpoint's own feature. The TypeScript was
//! `specs/web/api/v1/read-models-only/readModelsOnly.steps.ts`.
use cucumber::given;
use serde_json::json;

use crate::support::control::{Method, call};
use crate::support::world::WebWorld;

#[given("the API may not read the events")]
async fn the_api_may_not_read_the_events(_world: &mut WebWorld) {
    let answer = call(
        Method::Post,
        "/event-store/api-reads",
        Some(json!({ "refused": true })),
    )
    .await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}
