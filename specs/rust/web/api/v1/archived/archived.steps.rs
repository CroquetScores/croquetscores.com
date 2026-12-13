//! The public API's list of the tournaments that were archived (`archived.feature`), asked as an app
//! asks: plain requests, with the key as a bearer token when it has one. The TypeScript is
//! `specs/web/api/v1/archived/archived.steps.ts`.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::tournament_id_of;
use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::support::control::{Method, call};
use crate::support::world::WebWorld;

fn path_of(more: &[(&str, &str)]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(more)
        .finish();
    if asks.is_empty() {
        "/api/v1/tournaments/archived".to_owned()
    } else {
        format!("/api/v1/tournaments/archived?{asks}")
    }
}

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

#[given("the archived tournaments are asked with that key")]
#[when("the archived tournaments are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, &path_of(&[]), &headers).await;
}

#[when("the archived tournaments are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld) {
    asked(world, &path_of(&[]), &[]).await;
}

#[when(expr = "the archived tournaments are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, &path_of(&[]), &bearer(&key)).await;
}

#[when(expr = "the archived tournaments are asked with that key archived since {string}")]
async fn asked_archived_since(world: &mut WebWorld, moment: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("archivedSince", &moment)]), &headers).await;
}

#[when(expr = "the archived tournaments are asked with that key and a page size of {int}")]
async fn asked_with_a_page_size(world: &mut WebWorld, size: i64) {
    let headers = with_that_key(world);
    let size = size.to_string();
    asked(world, &path_of(&[("pageSize", &size)]), &headers).await;
}

#[when(expr = "the archived tournaments are asked with that key and a page size of {string}")]
async fn asked_with_a_page_size_said(world: &mut WebWorld, size: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("pageSize", &size)]), &headers).await;
}

#[when(
    expr = "the archived tournaments are asked for page {int} with that key and a page size of {int}"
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

#[when(expr = "the archived tournaments are asked for page {string} with that key")]
async fn asked_for_a_page_said(world: &mut WebWorld, page: String) {
    let headers = with_that_key(world);
    asked(world, &path_of(&[("page", &page)]), &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none.
#[when("the archived tournaments are asked again with that key and the mark it gave")]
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
#[given("every tournament has been archived")]
async fn every_tournament_has_been_archived(world: &mut WebWorld) {
    let names: Vec<String> = world.tournaments.keys().cloned().collect();
    for name in names {
        let answer = call(
            Method::Post,
            "/tournaments/archive",
            Some(json!({
                "manager": "organiser@example.com",
                "id": tournament_id_of(world, &name),
            })),
        )
        .await;
        assert_eq!(
            answer.status, 200,
            "The site would not archive it: {}",
            answer.body
        );
    }
}

#[given(expr = "{string} has restored the tournament {string}")]
async fn has_restored_the_tournament(world: &mut WebWorld, manager: String, name: String) {
    let answer = call(
        Method::Post,
        "/tournaments/restore",
        Some(json!({ "manager": manager, "id": tournament_id_of(world, &name) })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not restore it: {}",
        answer.body
    );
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

#[then(regex = r#"^the archived tournaments are ("[^"]+"(?: and "[^"]+")*)$"#)]
async fn the_archived_tournaments_are(world: &mut WebWorld, names: String) {
    let mut wanted: Vec<Value> = regex::Regex::new(r#""([^"]+)""#)
        .expect("the pattern")
        .captures_iter(&names)
        .map(|each| Value::String(tournament_id_of(world, &each[1])))
        .collect();
    let mut found: Vec<Value> = listed(world)
        .iter()
        .map(|each| each.get("tournamentId").cloned().unwrap_or(Value::Null))
        .collect();
    let order = |one: &Value, other: &Value| one.to_string().cmp(&other.to_string());
    wanted.sort_by(order);
    found.sort_by(order);
    assert_eq!(found, wanted);
}

#[then("no tournaments are listed as archived")]
async fn no_tournaments_are_listed_as_archived(world: &mut WebWorld) {
    assert_eq!(listed(world), &Vec::<Value>::new());
}

#[then(expr = "the page lists {int} archived tournaments")]
async fn the_page_lists_archived_tournaments(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the archived tournament {string} says its id")]
async fn says_its_id(world: &mut WebWorld, name: String) {
    assert_eq!(
        named(world, &name).get("tournamentId"),
        Some(&Value::String(tournament_id_of(world, &name)))
    );
}

#[then(expr = "the archived tournament {string} says it was archived at {string}")]
async fn says_it_was_archived_at(world: &mut WebWorld, name: String, moment: String) {
    assert_eq!(
        named(world, &name).get("archivedAt"),
        Some(&Value::String(moment))
    );
}

#[then(expr = "the archived tournament {string} says a mark of itself")]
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
