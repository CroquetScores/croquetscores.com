//! What a tournament is, changed through the API (`tournament_details.feature`), asked as an app
//! asks: a plain request that sends only what is to change, signed in by a session, a key or
//! neither, as the scenario chose.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_tournament_at_address_tournament_at_address::Changes;
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::world::WebWorld;

// The tournament by the part of its id after "tournament/", which is also where it is read.
fn address_of(world: &WebWorld, name: &str) -> String {
    format!("/api/v1/tournaments/{}", bare(world, name))
}

#[given(expr = "the tournament {string} is renamed {string}")]
#[when(expr = "the tournament {string} is renamed {string}")]
async fn the_tournament_is_renamed(world: &mut WebWorld, name: String, renamed: String) {
    let path = address_of(world, &name);
    told(
        world,
        Method::PATCH,
        &path,
        Some(json!({ "name": renamed })),
    )
    .await;
}

#[given(regex = r#"^the tournament "([^"]*)" is moved to the (sport|country) "([^"]*)"$"#)]
#[when(regex = r#"^the tournament "([^"]*)" is moved to the (sport|country) "([^"]*)"$"#)]
async fn the_tournament_is_moved(world: &mut WebWorld, name: String, field: String, to: String) {
    let path = address_of(world, &name);
    told(world, Method::PATCH, &path, Some(json!({ field: to }))).await;
}

#[given(expr = "the tournament {string} is moved to the country {string} and the region {string}")]
async fn the_tournament_is_moved_to_the_region(
    world: &mut WebWorld,
    name: String,
    country: String,
    region: String,
) {
    let path = address_of(world, &name);
    let change = json!({ "country": country, "region": region });
    told(world, Method::PATCH, &path, Some(change)).await;
}

// What the scenario said is to change, and nothing more, as an app sends it. The steps that say it
// are the website's own interface's (`tournament_at_address.steps.rs`), which say a change the same
// way.
#[when(expr = "the change is sent to the tournament {string}")]
async fn the_change_is_sent_to_the_tournament(world: &mut WebWorld, name: String) {
    let path = address_of(world, &name);
    let change = Value::Object(world.kept_mut::<Changes>().0.clone());
    told(world, Method::PATCH, &path, Some(change)).await;
}

// A field no tournament has, as a misspelt one would be.
#[when(expr = "the tournament {string} is sent a change to its {string}")]
async fn the_tournament_is_sent_a_change_to(world: &mut WebWorld, name: String, field: String) {
    let path = address_of(world, &name);
    told(
        world,
        Method::PATCH,
        &path,
        Some(json!({ field: "Anything" })),
    )
    .await;
}

#[when(expr = "a tournament with a malformed id is renamed {string}")]
async fn a_tournament_with_a_malformed_id_is_renamed(world: &mut WebWorld, renamed: String) {
    told(
        world,
        Method::PATCH,
        "/api/v1/tournaments/not-a-tournament",
        Some(json!({ "name": renamed })),
    )
    .await;
}

#[then(expr = "the API says the tournament is found at {string}")]
async fn the_api_says_the_tournament_is_found_at(world: &mut WebWorld, address: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        answer.field("address"),
        Some(&Value::String(address)),
        "{}",
        answer.body
    );
}
