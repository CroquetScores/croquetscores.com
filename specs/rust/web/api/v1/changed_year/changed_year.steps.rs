//! The public API's list of the tournaments whose year has changed (`changed_year.feature`), asked as
//! an app asks: plain requests, with the key as a bearer token when it has one. The TypeScript is
//! `specs/web/api/v1/changed-year/changedYear.steps.ts`.
use cucumber::{given, then, when};
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::tournament_id_of;
use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::support::tournaments::change_tournament;
use crate::support::world::WebWorld;

fn path_of(more: &[(&str, &str)]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(more)
        .finish();
    if asks.is_empty() {
        "/api/v1/tournaments/changed-year".to_owned()
    } else {
        format!("/api/v1/tournaments/changed-year?{asks}")
    }
}

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

#[given("the tournaments that changed year are asked with that key")]
#[when("the tournaments that changed year are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, &path_of(&[]), &headers).await;
}

#[when("the tournaments that changed year are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld) {
    asked(world, &path_of(&[]), &[]).await;
}

#[when(expr = "the tournaments that changed year are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, &path_of(&[]), &bearer(&key)).await;
}

#[when(expr = "the tournaments that changed year are asked with that key changed since {string}")]
async fn asked_changed_since(world: &mut WebWorld, moment: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("changedSince", &moment)]), &headers).await;
}

#[when(expr = "the tournaments that changed year are asked with that key and a page size of {int}")]
async fn asked_with_a_page_size(world: &mut WebWorld, size: i64) {
    let headers = with_that_key(world);
    let size = size.to_string();
    asked(world, &path_of(&[("pageSize", &size)]), &headers).await;
}

#[when(
    expr = "the tournaments that changed year are asked with that key and a page size of {string}"
)]
async fn asked_with_a_page_size_said(world: &mut WebWorld, size: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("pageSize", &size)]), &headers).await;
}

#[when(
    expr = "the tournaments that changed year are asked for page {int} with that key and a page size of {int}"
)]
async fn asked_for_a_page_with_a_page_size(world: &mut WebWorld, page: i64, size: i64) {
    let headers = with_that_key(world);
    let (page, size) = (page.to_string(), size.to_string());
    asked(
        world,
        &path_of(&[("page", &page), ("pageSize", &size)]),
        &headers,
    )
    .await;
}

#[when(expr = "the tournaments that changed year are asked for page {string} with that key")]
async fn asked_for_a_page_said(world: &mut WebWorld, page: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("page", &page)]), &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none.
#[when("the tournaments that changed year are asked again with that key and the mark it gave")]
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
    asked(world, &path_of(&[]), &headers).await;
}

// Each as it was made, whatever it is called now: the scenarios that make many care about none
// of them.
#[given(expr = "every tournament has been moved to the year {int}")]
async fn every_tournament_has_been_moved_to_the_year(world: &mut WebWorld, year: i32) {
    let names: Vec<String> = world.tournaments.keys().cloned().collect();
    let at = format!("{year}-06-06T00:00:00Z");
    let mut changed = Map::new();
    changed.insert("starts".to_owned(), Value::String(at.clone()));
    changed.insert("finishes".to_owned(), Value::String(at));
    for name in names {
        change_tournament(world, &name, &changed).await;
    }
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("tournaments")
        .and_then(Value::as_array)
        .expect("The API listed no tournaments.")
}

fn named<'a>(world: &'a WebWorld, name: &str) -> &'a Value {
    let id = Value::String(tournament_id_of(world, name));
    listed(world)
        .iter()
        .find(|each| each.get("tournamentId") == Some(&id))
        .unwrap_or_else(|| panic!("{name} was not listed."))
}

fn ids_of(world: &WebWorld, names: &[String]) -> Vec<Value> {
    let mut ids: Vec<Value> = names
        .iter()
        .map(|name| Value::String(tournament_id_of(world, name)))
        .collect();
    ids.sort_by_key(ToString::to_string);
    ids
}

#[then(regex = r"^the tournaments listed as having changed year are (.+)$")]
async fn the_tournaments_listed_as_having_changed_year_are(world: &mut WebWorld, names: String) {
    let wanted: Vec<String> = regex::Regex::new(r#""([^"]+)""#)
        .expect("the pattern")
        .captures_iter(&names)
        .map(|each| each[1].to_owned())
        .collect();
    let mut found: Vec<Value> = listed(world)
        .iter()
        .map(|each| each.get("tournamentId").cloned().unwrap_or(Value::Null))
        .collect();
    found.sort_by_key(ToString::to_string);
    assert_eq!(found, ids_of(world, &wanted));
}

#[then("no tournaments are listed as having changed year")]
async fn no_tournaments_are_listed_as_having_changed_year(world: &mut WebWorld) {
    assert_eq!(listed(world), &Vec::<Value>::new());
}

#[then(expr = "the page lists {int} tournaments that changed year")]
async fn the_page_lists_tournaments_that_changed_year(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the tournament {string} that changed year says its id")]
async fn says_its_id(world: &mut WebWorld, name: String) {
    assert_eq!(
        named(world, &name).get("tournamentId"),
        Some(&Value::String(tournament_id_of(world, &name)))
    );
}

#[then(expr = "the tournament {string} that changed year says its previous year is {int}")]
async fn says_its_previous_year_is(world: &mut WebWorld, name: String, year: i64) {
    assert_eq!(named(world, &name).get("previousYear"), Some(&json!(year)));
}

#[then(expr = "the tournament {string} that changed year says its new year is {int}")]
async fn says_its_new_year_is(world: &mut WebWorld, name: String, year: i64) {
    assert_eq!(named(world, &name).get("newYear"), Some(&json!(year)));
}

#[then(expr = "the tournament {string} that changed year says a mark of itself")]
async fn says_a_mark_of_itself(world: &mut WebWorld, name: String) {
    let mark = named(world, &name)
        .get("etag")
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        regex::Regex::new(r#"^"[^"]+"$"#)
            .expect("the pattern")
            .is_match(mark),
        "{mark}"
    );
}
