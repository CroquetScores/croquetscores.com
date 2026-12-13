//! The public API's list of the formats a tournament may be played in (`formats.feature`), asked as
//! an app asks: plain requests, with the key as a bearer token when it has one. The TypeScript is
//! `specs/web/api/v1/formats/formats.steps.ts`.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::support::world::WebWorld;

const PATH: &str = "/api/v1/tournaments/formats";

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

fn in_language(language: &str) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("language", language)
        .finish();
    format!("{PATH}?{asks}")
}

// As JavaScript's encodeURIComponent writes a value: everything but letters, digits and
// `-_.!~*'()` escaped.
fn encode_uri_component(value: &str) -> String {
    const KEPT: &[u8] = b"-_.!~*'()";
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || KEPT.contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

#[given("the formats are asked with that key")]
#[when("the formats are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, PATH, &headers).await;
}

#[when("the formats are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld) {
    asked(world, PATH, &[]).await;
}

#[when(expr = "the formats are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, PATH, &bearer(&key)).await;
}

#[when(expr = "the formats are asked with that key in the language {string}")]
async fn asked_in_the_language(world: &mut WebWorld, language: String) {
    let mut headers = with_that_key(world);
    headers.push(("accept-language".to_owned(), language));
    asked(world, PATH, &headers).await;
}

#[when(expr = "the formats are asked with that key and the language {string}")]
async fn asked_with_the_language(world: &mut WebWorld, language: String) {
    let headers = with_that_key(world);
    asked(world, &in_language(&language), &headers).await;
}

// Said twice, as a caller that builds its address from two settings might.
#[when(expr = "the formats are asked with that key and the languages {string} and {string}")]
async fn asked_with_two_languages(world: &mut WebWorld, first: String, second: String) {
    let headers = with_that_key(world);
    let path = format!(
        "{PATH}?language={}&language={}",
        encode_uri_component(&first),
        encode_uri_component(&second)
    );
    asked(world, &path, &headers).await;
}

#[when(
    expr = "the formats are asked with that key and the language {string} in the language {string}"
)]
async fn asked_with_the_language_in_a_browser_language(
    world: &mut WebWorld,
    language: String,
    browser: String,
) {
    let mut headers = with_that_key(world);
    headers.push(("accept-language".to_owned(), browser));
    asked(world, &in_language(&language), &headers).await;
}

// As something in front of the site would say which website was asked for, since the host of a
// plain request is the machine the specs run on.
#[when(expr = "the formats are asked with that key on the site {string}")]
async fn asked_on_the_site(world: &mut WebWorld, host: String) {
    let mut headers = with_that_key(world);
    headers.push(("x-forwarded-host".to_owned(), host));
    asked(world, PATH, &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none.
#[when("the formats are asked again with that key and the mark it gave")]
async fn asked_again_with_the_mark(world: &mut WebWorld) {
    let earlier = match scene_of(world).earlier.clone() {
        Some(earlier) => earlier,
        None => answered(world).clone(),
    };
    let mark = earlier
        .header("etag")
        .expect("The API gave no mark.")
        .to_owned();
    scene_of(world).earlier = Some(earlier);
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    asked(world, PATH, &headers).await;
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("formats")
        .and_then(Value::as_array)
        .expect("The API listed no formats.")
}

fn coded<'a>(world: &'a WebWorld, code: &str) -> &'a Value {
    listed(world)
        .iter()
        .find(|each| each.get("code") == Some(&json!(code)))
        .unwrap_or_else(|| panic!("{code} was not listed."))
}

#[then(regex = r"^(\d+) formats? (?:is|are) listed$")]
async fn formats_are_listed(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count + 1);
}

#[then(expr = "the format {string} is listed")]
async fn the_format_is_listed(world: &mut WebWorld, code: String) {
    coded(world, &code);
}

#[then(expr = "the first format listed is {string}")]
async fn the_first_format_listed_is(world: &mut WebWorld, code: String) {
    assert_eq!(
        listed(world).first().and_then(|first| first.get("code")),
        Some(&json!(code))
    );
}

#[then(expr = "the format {string} says its name is {string}")]
async fn the_format_says_its_name_is(world: &mut WebWorld, code: String, name: String) {
    assert_eq!(coded(world, &code).get("name"), Some(&json!(name)));
}

#[then(expr = "the format {string} says it is played by teams")]
async fn the_format_is_played_by_teams(world: &mut WebWorld, code: String) {
    assert_eq!(coded(world, &code).get("teams"), Some(&json!(true)));
}

#[then(expr = "the format {string} says it is not played by teams")]
async fn the_format_is_not_played_by_teams(world: &mut WebWorld, code: String) {
    assert_eq!(coded(world, &code).get("teams"), Some(&json!(false)));
}

#[then(expr = "the format {string} says it draws a test level")]
async fn the_format_draws_a_test_level(world: &mut WebWorld, code: String) {
    assert_eq!(
        coded(world, &code).get("drawsLevelTests"),
        Some(&json!(true))
    );
}

#[then(expr = "the format {string} says it does not draw a test level")]
async fn the_format_does_not_draw_a_test_level(world: &mut WebWorld, code: String) {
    assert_eq!(
        coded(world, &code).get("drawsLevelTests"),
        Some(&json!(false))
    );
}

#[then("the API says the answer depends on the Accept-Language header")]
async fn the_answer_depends_on_accept_language(world: &mut WebWorld) {
    let vary = answered(world).header("vary").unwrap_or_default();
    assert!(vary.to_lowercase().contains("accept-language"), "{vary}");
}

#[then("the API says the answer depends on the Cookie header")]
async fn the_answer_depends_on_the_cookie(world: &mut WebWorld) {
    let vary = answered(world).header("vary").unwrap_or_default();
    assert!(vary.to_lowercase().contains("cookie"), "{vary}");
}
