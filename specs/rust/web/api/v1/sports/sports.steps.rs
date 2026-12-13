//! The public API's list of the sports a site offers (`sports.feature`), asked as an app asks: plain
//! requests, with the key as a bearer token when it has one. The TypeScript is
//! `specs/web/api/v1/sports/sports.steps.ts`.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::support::world::WebWorld;

const PATH: &str = "/api/v1/tournaments/sports";

// Asked of the site the scenario said it was served as, which `asked` does not say on its own: it
// sends only the key.
async fn asked_of_the_site(world: &mut WebWorld, headers: Headers, at: &str) {
    let mut sent: Headers = world
        .extra_headers
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    sent.extend(headers);
    asked(world, at, &sent).await;
}

fn in_languages(languages: &[&str]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(languages.iter().map(|language| ("language", *language)))
        .finish();
    format!("{PATH}?{asks}")
}

#[when("the sports are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = bearer(&key_made(world));
    asked_of_the_site(world, headers, PATH).await;
}

#[given("the sports are asked with no key")]
#[when("the sports are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld) {
    asked_of_the_site(world, Vec::new(), PATH).await;
}

#[when(expr = "the sports are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked_of_the_site(world, bearer(&key), PATH).await;
}

#[when(expr = "the sports are asked with no key in the language {string}")]
async fn asked_in_the_language(world: &mut WebWorld, language: String) {
    asked_of_the_site(world, Vec::new(), &in_languages(&[&language])).await;
}

#[when(expr = "the sports are asked with no key in the languages {string} and {string}")]
async fn asked_in_two_languages(world: &mut WebWorld, one: String, other: String) {
    asked_of_the_site(world, Vec::new(), &in_languages(&[&one, &other])).await;
}

// What a browser sends of itself, which the API is not to go by.
#[when(expr = "the sports are asked with no key, the browser preferring {string}")]
async fn asked_with_the_browser_preferring(world: &mut WebWorld, language: String) {
    let headers = vec![("accept-language".to_owned(), language)];
    asked_of_the_site(world, headers, PATH).await;
}

// With the mark of the first full answer, since a 304 repeats none.
#[when("the sports are asked again with no key and the mark it gave")]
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
    asked_of_the_site(world, vec![("if-none-match".to_owned(), mark)], PATH).await;
}

#[given("the mark of the answer is kept")]
async fn the_mark_of_the_answer_is_kept(world: &mut WebWorld) {
    let answer = answered(world).clone();
    scene_of(world).earlier = Some(answer);
}

#[then("the API gives a mark other than the one kept")]
async fn a_mark_other_than_the_one_kept(world: &mut WebWorld) {
    let kept = scene_of(world)
        .earlier
        .as_ref()
        .and_then(|earlier| earlier.header("etag"))
        .map(str::to_owned)
        .expect("No mark was kept.");
    let now = answered(world)
        .header("etag")
        .expect("The API gave no mark.");
    assert_ne!(now, kept);
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("sports")
        .and_then(Value::as_array)
        .expect("The API listed no sports.")
}

fn code_at(world: &WebWorld, index: usize) -> Option<&Value> {
    listed(world).get(index).and_then(|each| each.get("code"))
}

#[then(regex = r#"^the (first|second|third|fourth) sport is "([^"]*)"$"#)]
async fn the_sport_at_a_place_is(world: &mut WebWorld, place: String, code: String) {
    let index = ["first", "second", "third", "fourth"]
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows");
    assert_eq!(code_at(world, index), Some(&json!(code)));
}

#[then(regex = r"^there (?:is|are) (\d+) sports?$")]
async fn there_are_sports(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the sport {string} is named {string}")]
async fn the_sport_is_named(world: &mut WebWorld, code: String, name: String) {
    let found = listed(world)
        .iter()
        .find(|each| each.get("code") == Some(&json!(code)))
        .unwrap_or_else(|| panic!("{code} was not listed."));
    assert_eq!(found.get("name"), Some(&json!(name)));
}
