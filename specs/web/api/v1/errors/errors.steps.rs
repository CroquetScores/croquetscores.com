//! What the API says when it has nothing to give (`errors.feature`). Refusals of a request are asked
//! of the routes that make them, in their own features. The TypeScript was
//! `specs/web/api/v1/errors/errors.steps.ts`.
use cucumber::when;
use reqwest::Method;
use serde_json::{Map, Value};

use crate::api_v1_api_of_apps::{Answer, asked, scene_of, with_that_key};
use crate::support::http::client;
use crate::support::world::WebWorld;

#[when("the API is asked for its own address")]
async fn the_api_is_asked_for_its_own_address(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(world, "/api/v1", &headers).await;
}

#[when("the API is asked for its own address with a slash after it")]
async fn the_api_is_asked_for_its_own_address_with_a_slash(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(world, "/api/v1/", &headers).await;
}

#[when("the API is asked for an address there is nothing at")]
async fn the_api_is_asked_for_an_address_there_is_nothing_at(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(world, "/api/v1/nothing-here", &headers).await;
}

// Sent with whatever method the scenario names, TRACE and QUERY among them, which the TypeScript
// sends by Node's own client since fetch will not send a TRACE: what the site answers is what is
// asked about, whatever method asks it.
#[when(expr = "the API is asked by {string} for an address there is nothing at")]
async fn the_api_is_asked_by_a_method(world: &mut WebWorld, method: String) {
    let verb = Method::from_bytes(method.as_bytes())
        .unwrap_or_else(|failure| panic!("{method} is not a method: {failure}"));
    let mut request = client().request(verb, format!("{}/api/v1/nothing-here", world.base_url));
    for (name, value) in with_that_key(world) {
        request = request.header(name, value);
    }
    if method == "QUERY" {
        request = request.header("content-type", "text/plain");
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{method} was not answered: {failure}"));
    let status = answer.status().as_u16();
    let headers = answer.headers().clone();
    let text = answer.text().await.unwrap_or_default();
    // What is not JSON is said as it was, so that a scenario that meets it fails here and does not
    // wait for an answer that has already come.
    let body = if text.is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(&text).unwrap_or_else(|_| {
            panic!("{method} was answered {status} with what is not JSON: {text}")
        })
    };
    scene_of(world).answer = Some(Answer {
        status,
        headers,
        body,
    });
}

#[when("the API is asked for a tournament whose id has a slash in it")]
async fn the_api_is_asked_for_a_tournament_whose_id_has_a_slash_in_it(world: &mut WebWorld) {
    let headers = with_that_key(world);
    // %2F is a slash that is part of the segment and not between two.
    asked(
        world,
        "/api/v1/tournaments/spring%2Fopen/permissions",
        &headers,
    )
    .await;
}
