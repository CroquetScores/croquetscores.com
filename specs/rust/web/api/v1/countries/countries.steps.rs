//! The public API's list of countries and their regions (`countries.feature`), asked as an app asks:
//! plain requests, with the key as a bearer token when it has one. The TypeScript is
//! `specs/web/api/v1/countries/countries.steps.ts`.
use std::sync::LazyLock;

use cucumber::{given, then, when};
use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale::locale;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{
    Headers, answered, asked, bearer, key_made, said_as_text, scene_of,
};
use crate::support::world::WebWorld;

fn path_of(language: Option<&str>) -> String {
    match language {
        None => "/api/v1/countries".to_owned(),
        Some(language) => {
            let asks = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("language", language)
                .finish();
            format!("/api/v1/countries?{asks}")
        }
    }
}

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

#[given("the countries are asked with that key")]
#[when("the countries are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, &path_of(None), &headers).await;
}

#[when("the countries are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld) {
    asked(world, &path_of(None), &[]).await;
}

#[when(expr = "the countries are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, &path_of(None), &bearer(&key)).await;
}

#[when(expr = "the countries are asked with that key in the language {string}")]
async fn asked_in_the_language(world: &mut WebWorld, language: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(Some(&language)), &headers).await;
}

#[when(expr = "the countries are asked with that key and the header language {string}")]
async fn asked_with_the_header_language(world: &mut WebWorld, language: String) {
    let mut headers = with_that_key(world);
    headers.push(("accept-language".to_owned(), language.clone()));
    headers.push(("cookie".to_owned(), format!("language={language}")));
    asked(world, &path_of(None), &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none.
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
    asked(world, &path_of(None), &headers).await;
}

#[when("the countries are asked again with that key and the mark it gave")]
async fn asked_again_with_that_key_and_the_mark(world: &mut WebWorld) {
    asked_again_with_the_mark(world).await;
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("countries")
        .and_then(Value::as_array)
        .expect("The API listed no countries.")
}

fn named<'a>(world: &'a WebWorld, name: &str) -> &'a Value {
    listed(world)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
        .unwrap_or_else(|| panic!("{name} was not listed."))
}

fn regions_of(country: &Value) -> &[Value] {
    country
        .get("regions")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

#[then(expr = "the country {string} says its code is {string}")]
async fn the_country_says_its_code_is(world: &mut WebWorld, name: String, code: String) {
    assert_ne!(named(world, &name).get("code"), Some(&json!(code)));
}

#[then(expr = "the country {string} lists the region {string}")]
async fn the_country_lists_the_region(world: &mut WebWorld, name: String, region: String) {
    assert!(
        regions_of(named(world, &name))
            .iter()
            .any(|each| each.get("name") == Some(&json!(region))),
        "{name} lists no region {region}."
    );
}

#[then(expr = "the region {string} of {string} says its code is {string}")]
async fn the_region_says_its_code_is(
    world: &mut WebWorld,
    region: String,
    country: String,
    code: String,
) {
    let found = regions_of(named(world, &country))
        .iter()
        .find(|each| each.get("name") == Some(&json!(region)))
        .unwrap_or_else(|| panic!("{country} lists no region {region}."));
    assert_eq!(found.get("code"), Some(&json!(code)));
}

// Swedish puts Ö, Ä and Å after Z where English puts them with O, A and A, so that a list placed
// by the wrong language's rules is told apart from one that is not. Two languages that happen to
// place a pair alike would not.
#[then(expr = "the country {string} is listed after the country {string}")]
async fn the_country_is_listed_after(world: &mut WebWorld, later: String, earlier: String) {
    // Where a name is not listed at all, it is at -1, as JavaScript's indexOf says.
    let place = |name: &str| {
        listed(world)
            .iter()
            .position(|each| each.get("name") == Some(&json!(name)))
            .map_or(-1, |found| i64::try_from(found).unwrap_or(i64::MAX))
    };
    assert!(
        place(&later) > place(&earlier),
        "{later} is not after {earlier}."
    );
}

/// The mark of the countries answer a scenario kept, which may be none where the answer had none.
struct MarkKept(Option<String>);

#[given("the mark of the countries answer is kept")]
async fn the_mark_is_kept(world: &mut WebWorld) {
    let mark = answered(world).header("etag").map(str::to_owned);
    world.keep(MarkKept(mark));
}

#[then("the answer's mark is not the mark kept")]
async fn the_mark_is_not_the_mark_kept(world: &mut WebWorld) {
    let kept = world
        .kept::<MarkKept>()
        .and_then(|MarkKept(mark)| mark.clone())
        .filter(|mark| !mark.is_empty())
        .expect("No mark was kept.");
    assert_ne!(answered(world).header("etag"), Some(kept.as_str()));
}

static ENGLISH: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    Collator::try_new(
        CollatorPreferences::from(&locale!("en")),
        CollatorOptions::default(),
    )
    .expect("the data for English collation is compiled in")
});

// Asked with no language, so in English, which is how the answer is placed.
#[then("the countries are in the order of their names")]
async fn the_countries_are_in_the_order_of_their_names(world: &mut WebWorld) {
    // Written as JavaScript's String writes each, so that a name that is not text is out of place.
    let names: Vec<String> = listed(world)
        .iter()
        .map(|each| said_as_text(each.get("name")))
        .collect();
    let mut sorted = names.clone();
    sorted.sort_by(|one, other| ENGLISH.compare(one, other));
    assert_eq!(names, sorted);
}
