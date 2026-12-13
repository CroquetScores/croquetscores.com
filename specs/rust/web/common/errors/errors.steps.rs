//! The steps of `errors.feature`: addresses that are not there, or that cannot be read, asked for
//! with plain requests, and what the site answered and logged.
use cucumber::{then, when};
use serde_json::Value;

use crate::support::plain_requests::{PlainMethod, Plainly, answered_of, ask_plainly};
use crate::support::site::{logged_since, mark_the_log};
use crate::support::world::WebWorld;

/// Where the site's log stood before it was asked, so that what it logged is what the request
/// made it log.
struct LoggedFrom(usize);

async fn asked(world: &mut WebWorld, method: PlainMethod, path: &str, body: Option<&str>) {
    world.keep(LoggedFrom(mark_the_log()));
    ask_plainly(
        world,
        path,
        Plainly {
            method,
            body: body.map(str::to_owned),
            form: false,
        },
    )
    .await;
}

// An address of the API that takes a body, which is all these need of it: the body is refused
// before the route is reached.
const API_ROUTE: &str = "/api/site/api-keys/limits";

#[when("a page that is not there is asked for")]
async fn a_page_that_is_not_there_is_asked_for(world: &mut WebWorld) {
    asked(world, PlainMethod::Get, "/nothing-is-here", None).await;
}

#[when("an API address that is not there is asked for")]
async fn an_api_address_that_is_not_there_is_asked_for(world: &mut WebWorld) {
    asked(world, PlainMethod::Get, "/api/nothing-is-here", None).await;
}

// A null character in the slug, as "%00", where a scanner puts one. No tournament need be there:
// the address used to fail when it was looked up, before anything was found at it.
#[when("a tournament's address holding a null character is asked for")]
async fn a_tournaments_address_holding_a_null_character_is_asked_for(world: &mut WebWorld) {
    asked(world, PlainMethod::Get, "/2026/ac/spring%00", None).await;
}

// Matched by no route, so that it is the not-found handler that is asked whether the address is
// there, and not a route's.
#[when("an address of no page holding a null character is asked for")]
async fn an_address_of_no_page_holding_a_null_character_is_asked_for(world: &mut WebWorld) {
    asked(world, PlainMethod::Get, "/nothing-is-here%00", None).await;
}

#[when("an API address holding a null character is asked for")]
async fn an_api_address_holding_a_null_character_is_asked_for(world: &mut WebWorld) {
    asked(world, PlainMethod::Get, "/api/nothing-is-here%00", None).await;
}

// Said as the address carries it, escaped, since that is what is sent.
#[when(expr = "the home page is asked for with {string} in its query")]
async fn the_home_page_is_asked_for_with_in_its_query(world: &mut WebWorld, escaped: String) {
    asked(world, PlainMethod::Get, &format!("/?q={escaped}"), None).await;
}

// A body that says it is JSON and is not. The server refuses it itself, before any route runs.
#[when("something that cannot be read is sent to an API route")]
async fn something_that_cannot_be_read_is_sent_to_an_api_route(world: &mut WebWorld) {
    asked(world, PlainMethod::Post, API_ROUTE, Some("{")).await;
}

// What a program that scans the site sends: it says the body is JSON and then sends nothing.
#[when("an empty body that says it is JSON is sent to an API route")]
async fn an_empty_body_that_says_it_is_json_is_sent_to_an_api_route(world: &mut WebWorld) {
    asked(world, PlainMethod::Post, API_ROUTE, None).await;
}

// Named among what it varies by, rather than the whole header, so that adding something else to
// vary by does not fail a scenario about cookies.
fn varies_by(world: &WebWorld, what: &str) {
    let vary = answered_of(world).header("vary").unwrap_or_default();
    assert!(
        vary.split(',')
            .map(|each| each.trim().to_lowercase())
            .any(|each| each == what.to_lowercase()),
        "The answer varies by {vary}."
    );
}

#[then("the answer says it varies by the reader's cookies")]
async fn the_answer_says_it_varies_by_the_readers_cookies(world: &mut WebWorld) {
    varies_by(world, "Cookie");
}

#[then("the answer says it varies by the languages the browser asks for")]
async fn the_answer_says_it_varies_by_the_languages_the_browser_asks_for(world: &mut WebWorld) {
    varies_by(world, "Accept-Language");
}

#[then("the answer is that nothing is there")]
async fn the_answer_is_that_nothing_is_there(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 404, "{}", answered.body);
}

// 400, which says it could not be understood: not 422, which says it was understood and refused.
#[then("the route answers that it could not be read")]
async fn the_route_answers_that_it_could_not_be_read(world: &mut WebWorld) {
    assert_eq!(answered_of(world).status, 400);
}

// A warning is level 40 and above, as the site's log writes levels.
#[then("nothing is logged as a warning")]
async fn nothing_is_logged_as_a_warning(world: &mut WebWorld) {
    let from = world
        .kept::<LoggedFrom>()
        .map_or(0, |LoggedFrom(mark)| *mark);
    let warnings: Vec<String> = logged_since(from)
        .into_iter()
        .filter(|line| {
            serde_json::from_str::<Value>(line)
                .ok()
                .and_then(|said| said.get("level").and_then(Value::as_f64))
                .is_some_and(|level| level >= 40.0)
        })
        .collect();
    assert_eq!(warnings, Vec::<String>::new());
}
