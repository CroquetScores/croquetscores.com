//! The steps of `cross_site.feature`: a request described a part at a time, then sent, and judged
//! by whether the site refused it as coming from another site.
use cucumber::{given, then};

use crate::support::asking::http::client;
use crate::support::world::WebWorld;

/// What a scenario says about the request it sends, until it is judged: which website it is for,
/// and what a browser would say of where it came from.
struct Described {
    method: String,
    host: String,
    path: String,
    sec_fetch_site: Option<String>,
    origin: Option<String>,
}

fn described_of(world: &mut WebWorld) -> &mut Described {
    // Kept as an Option so that kept_mut has a default to make, and a scenario that describes
    // nothing first is told so rather than sending an empty request.
    world
        .kept_mut::<Option<Described>>()
        .as_mut()
        .expect("No request has been described.")
}

#[given(expr = "a {word} request addressed to {string}")]
async fn a_request_addressed_to(world: &mut WebWorld, method: String, host: String) {
    world.keep(Some(Described {
        method,
        host,
        // An address of the API that is not there and not the site's own API, so that what is
        // judged is where a change came from, before any route is looked for.
        path: "/api/nothing-is-here".to_owned(),
        sec_fetch_site: None,
        origin: None,
    }));
}

#[given(expr = "it asks for the path {string}")]
async fn it_asks_for_the_path(world: &mut WebWorld, path: String) {
    described_of(world).path = path;
}

#[given(expr = "the browser says it came from {string}")]
async fn the_browser_says_it_came_from(world: &mut WebWorld, from: String) {
    described_of(world).sec_fetch_site = Some(from);
}

#[given("the browser does not say where it came from")]
async fn the_browser_does_not_say_where_it_came_from(world: &mut WebWorld) {
    described_of(world).sec_fetch_site = None;
}

#[given(expr = "its origin is {string}")]
async fn its_origin_is(world: &mut WebWorld, origin: String) {
    described_of(world).origin = Some(origin);
}

#[given("it has no origin")]
async fn it_has_no_origin(world: &mut WebWorld) {
    described_of(world).origin = None;
}

// Sent to the path described, where the answer names a refusal by its code. An answer to HEAD has
// no body to name it in, and a page outside the API may not show the code, so a 403 is taken as a
// refusal as well: nothing else answers an address that is not there with one, and an assertion
// that a request was let through is the stronger for counting either.
async fn refused_by_the_site(world: &mut WebWorld) -> bool {
    let base_url = world.base_url.clone();
    let request = described_of(world);
    let method = reqwest::Method::from_bytes(request.method.as_bytes())
        .unwrap_or_else(|_| panic!("{} is not a method.", request.method));
    let mut sent = client()
        .request(method, format!("{base_url}{}", request.path))
        .header("x-forwarded-host", &request.host);
    if let Some(from) = &request.sec_fetch_site {
        sent = sent.header("sec-fetch-site", from);
    }
    if let Some(origin) = &request.origin {
        sent = sent.header("origin", origin);
    }
    let response = sent
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The request was not answered: {failure}"));
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return true;
    }
    let body = response.text().await.unwrap_or_default();
    body.contains("Request.CrossSite")
}

#[then("it is let through")]
async fn it_is_let_through(world: &mut WebWorld) {
    assert!(!refused_by_the_site(world).await, "It was refused.");
}

#[then("it is refused")]
async fn it_is_refused(world: &mut WebWorld) {
    assert!(refused_by_the_site(world).await, "It was let through.");
}
