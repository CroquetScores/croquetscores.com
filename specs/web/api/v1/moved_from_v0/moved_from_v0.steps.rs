//! The old `/api/v0` address (`moved_from_v0.feature`), asked as an app asks, but not followed, so that
//! what the site said about where to go can be seen. The run's client follows no redirect, which
//! is what fetch's `redirect: "manual"` asked for in the TypeScript steps this was ported from,
//! `specs/web/api/v1/moved-from-v0/movedFromV0.steps.ts`, which went with the TypeScript site.
use cucumber::{then, when};
use reqwest::Method;

use crate::support::http::client;
use crate::support::world::WebWorld;

/// What the site answered last: its status and where it said to go, where it said.
struct Moved {
    status: u16,
    location: Option<String>,
}

fn answer_of(world: &WebWorld) -> &Moved {
    world.kept::<Moved>().expect("Nothing has been asked.")
}

async fn sent(world: &mut WebWorld, path: &str, method: Method, with_body: bool) {
    let mut request = client().request(method, format!("{}{path}", world.base_url));
    if with_body {
        request = request
            .header("content-type", "application/json")
            .body("{}");
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = answer.status().as_u16();
    let location = answer
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    // Read to the end, as fetch's answer is, so the connection is left clean.
    let _ = answer.bytes().await;
    world.keep(Moved { status, location });
}

#[when(expr = "{string} is asked without following where it is sent")]
async fn asked_without_following(world: &mut WebWorld, path: String) {
    sent(world, &path, Method::GET, false).await;
}

#[when(expr = "{string} is posted without following where it is sent")]
async fn posted_without_following(world: &mut WebWorld, path: String) {
    sent(world, &path, Method::POST, true).await;
}

#[when(expr = "{string} is sent as {string} without following where it is sent")]
async fn sent_as_without_following(world: &mut WebWorld, path: String, method: String) {
    let verb = Method::from_bytes(method.as_bytes())
        .unwrap_or_else(|failure| panic!("{method} is not a method: {failure}"));
    // A removal carries nothing, and a body is not claimed for it.
    sent(world, &path, verb, method != "DELETE").await;
}

#[when(expr = "{string} is asked by a browser's preflight")]
async fn asked_by_a_preflight(world: &mut WebWorld, path: String) {
    sent(world, &path, Method::OPTIONS, false).await;
}

// 308 and not 301 or 302, which a client may answer by asking again with GET.
#[then("the answer is a redirect that keeps the method")]
async fn the_answer_is_a_redirect_that_keeps_the_method(world: &mut WebWorld) {
    assert_eq!(answer_of(world).status, 308);
}

#[then("the answer is not a redirect")]
async fn the_answer_is_not_a_redirect(world: &mut WebWorld) {
    assert_eq!(answer_of(world).location, None);
}

#[then(expr = "it is sent to {string}")]
async fn it_is_sent_to(world: &mut WebWorld, path: String) {
    assert_eq!(answer_of(world).location.as_deref(), Some(path.as_str()));
}
