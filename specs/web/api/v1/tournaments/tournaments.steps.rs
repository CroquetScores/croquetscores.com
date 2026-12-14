//! The public API's list of a year's tournaments (`tournaments.feature`), asked
//! as an app asks: plain requests, with the key as a bearer token when it has
//! one.
use std::collections::HashMap;

use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::tournament_id_of;
use crate::api_v1_api_of_apps::{
    Answer, answered, asked, bearer, said_as_text, scene_of, with_that_key,
};
use crate::support::world::WebWorld;

// Always with a question mark, even where nothing is asked.
fn list_path(year: Option<&str>, more: &[(&str, &str)]) -> String {
    let mut asks = url::form_urlencoded::Serializer::new(String::new());
    if let Some(year) = year {
        asks.append_pair("year", year);
    }
    asks.extend_pairs(more);
    format!("/api/v1/tournaments?{}", asks.finish())
}

#[given(expr = "the tournaments of {int} are asked with that key")]
#[when(expr = "the tournaments of {int} are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld, year: i64) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, &list_path(Some(&year.to_string()), &[]), &headers).await;
}

#[when(expr = "the tournaments of {string} are asked with that key")]
async fn asked_of_a_year_said(world: &mut WebWorld, year: String) {
    let headers = with_that_key(world);
    asked(world, &list_path(Some(&year), &[]), &headers).await;
}

#[when(expr = "the tournaments of {int} are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld, year: i64) {
    asked(world, &list_path(Some(&year.to_string()), &[]), &[]).await;
}

#[when(expr = "the tournaments of {int} are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, year: i64, key: String) {
    asked(
        world,
        &list_path(Some(&year.to_string()), &[]),
        &bearer(&key),
    )
    .await;
}

#[when("the tournaments are asked with that key and no year")]
async fn asked_with_no_year(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(world, &list_path(None, &[]), &headers).await;
}

#[when(expr = "the tournaments of {int} in the sport {string} are asked with that key")]
async fn asked_in_the_sport(world: &mut WebWorld, year: i64, sport: String) {
    let headers = with_that_key(world);
    let path = list_path(Some(&year.to_string()), &[("sport", &sport)]);
    asked(world, &path, &headers).await;
}

// Of a website named, as something in front of the site would say it, since the API's other steps
// say none and "a site served as" tells the browser alone.
#[when(expr = "the tournaments of {int} in the sport {string} are asked of {string} with that key")]
async fn asked_in_the_sport_of(world: &mut WebWorld, year: i64, sport: String, website: String) {
    let mut headers = with_that_key(world);
    headers.push(("x-forwarded-host".to_owned(), website));
    let path = list_path(Some(&year.to_string()), &[("sport", &sport)]);
    asked(world, &path, &headers).await;
}

#[when(expr = "the tournaments of {int} are asked with that key and a page size of {int}")]
async fn asked_with_a_page_size(world: &mut WebWorld, year: i64, size: i64) {
    let headers = with_that_key(world);
    let size = size.to_string();
    let path = list_path(Some(&year.to_string()), &[("pageSize", &size)]);
    asked(world, &path, &headers).await;
}

#[when(expr = "the tournaments of {int} are asked with that key and a page size of {string}")]
async fn asked_with_a_page_size_said(world: &mut WebWorld, year: i64, size: String) {
    let headers = with_that_key(world);
    let path = list_path(Some(&year.to_string()), &[("pageSize", &size)]);
    asked(world, &path, &headers).await;
}

#[when(
    expr = "the tournaments of {int} are asked for page {int} with that key and a page size of {int}"
)]
async fn asked_for_a_page_with_a_page_size(world: &mut WebWorld, year: i64, page: i64, size: i64) {
    let headers = with_that_key(world);
    let (page, size) = (page.to_string(), size.to_string());
    let path = list_path(
        Some(&year.to_string()),
        &[("page", &page), ("pageSize", &size)],
    );
    asked(world, &path, &headers).await;
}

#[when(expr = "the tournaments of {int} are asked for page {string} with that key")]
async fn asked_for_a_page_said(world: &mut WebWorld, year: i64, page: String) {
    let headers = with_that_key(world);
    let path = list_path(Some(&year.to_string()), &[("page", &page)]);
    asked(world, &path, &headers).await;
}

#[when(expr = "the tournaments of {int} are asked with that key changed since {string}")]
async fn asked_changed_since(world: &mut WebWorld, year: i64, moment: String) {
    let headers = with_that_key(world);
    let path = list_path(Some(&year.to_string()), &[("changedSince", &moment)]);
    asked(world, &path, &headers).await;
}

fn header_of<'a>(answer: &'a Answer, name: &str) -> &'a str {
    answer
        .header(name)
        .unwrap_or_else(|| panic!("The API sent no {name}."))
}

// Each asks with the mark of the first full answer, since a 304 repeats none, so a scenario that
// asks again more than once asks about the same thing.
#[given(expr = "the tournaments of {int} are asked again with that key and the mark it gave")]
#[when(expr = "the tournaments of {int} are asked again with that key and the mark it gave")]
async fn asked_again_with_the_mark(world: &mut WebWorld, year: i64) {
    if scene_of(world).earlier.is_none() {
        let first = answered(world).clone();
        scene_of(world).earlier = Some(first);
    }
    let earlier = scene_of(world).earlier.as_ref().expect("the answer kept");
    let mark = header_of(earlier, "etag").to_owned();
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    asked(world, &list_path(Some(&year.to_string()), &[]), &headers).await;
}

#[when(expr = "the tournaments of {int} are asked again with that key and the date it gave")]
async fn asked_again_with_the_date(world: &mut WebWorld, year: i64) {
    let date = header_of(answered(world), "last-modified").to_owned();
    let mut headers = with_that_key(world);
    headers.push(("if-modified-since".to_owned(), date));
    asked(world, &list_path(Some(&year.to_string()), &[]), &headers).await;
}

#[given(expr = "the tournaments of {int} have been asked {int} times with that key")]
async fn asked_times_with_that_key(world: &mut WebWorld, year: i64, times: u32) {
    for _ in 0..times {
        let headers = with_that_key(world);
        asked(world, &list_path(Some(&year.to_string()), &[]), &headers).await;
    }
}

#[given(expr = "the tournaments of {int} have been asked {int} times with no key")]
async fn asked_times_with_no_key(world: &mut WebWorld, year: i64, times: u32) {
    for _ in 0..times {
        asked(world, &list_path(Some(&year.to_string()), &[]), &[]).await;
    }
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("tournaments")
        .and_then(Value::as_array)
        .expect("The API listed no tournaments.")
}

fn named_in_list<'a>(world: &'a WebWorld, name: &str) -> &'a Value {
    listed(world)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
        .unwrap_or_else(|| panic!("{name} was not listed."))
}

fn field_of<'a>(world: &'a WebWorld, name: &str, field: &str) -> Option<&'a Value> {
    named_in_list(world, name).get(field)
}

#[then(regex = r"^the tournaments listed are (.+)$")]
async fn the_tournaments_listed_are(world: &mut WebWorld, names: String) {
    let mut wanted: Vec<Value> = regex::Regex::new(r#""([^"]+)""#)
        .expect("the pattern")
        .captures_iter(&names)
        .map(|each| Value::String(each[1].to_owned()))
        .collect();
    let mut found: Vec<Value> = listed(world)
        .iter()
        .map(|each| each.get("name").cloned().unwrap_or(Value::Null))
        .collect();
    wanted.sort_by_key(ToString::to_string);
    found.sort_by_key(ToString::to_string);
    assert_eq!(found, wanted);
}

#[then("no tournaments are listed")]
async fn no_tournaments_are_listed(world: &mut WebWorld) {
    assert_eq!(listed(world), &Vec::<Value>::new());
}

#[then(expr = "the page lists {int} tournaments")]
async fn the_page_lists_tournaments(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the tournament {string} says its id")]
async fn the_tournament_says_its_id(world: &mut WebWorld, name: String) {
    let id = tournament_id_of(world, &name);
    assert_eq!(field_of(world, &name, "id"), Some(&json!(id)));
}

// A step for each field.
#[then(
    regex = r#"^the tournament "([^"]*)" says (it starts on|it finishes on|its country is|its region is|its sport is|it last changed at) "([^"]*)"$"#
)]
async fn the_tournament_says_of_itself(
    world: &mut WebWorld,
    name: String,
    said: String,
    value: String,
) {
    let field = match said.as_str() {
        "it starts on" => "starts",
        "it finishes on" => "finishes",
        "its country is" => "country",
        "its region is" => "region",
        "its sport is" => "sport",
        "it last changed at" => "changedAt",
        other => panic!("{other} is not something a tournament listed says."),
    };
    assert_eq!(field_of(world, &name, field), Some(&json!(value)));
}

/// The marks of the tournaments the scenario kept, by name.
#[derive(Default)]
struct MarksKept(HashMap<String, Option<Value>>);

#[then(expr = "the tournament {string} says a mark of itself")]
async fn the_tournament_says_a_mark_of_itself(world: &mut WebWorld, name: String) {
    let mark = said_as_text(field_of(world, &name, "etag"));
    assert!(
        regex::Regex::new(r#"^"[^"]+"$"#)
            .expect("the pattern")
            .is_match(&mark),
        "{mark}"
    );
}

#[given(expr = "the mark of the tournament {string} is kept")]
async fn the_mark_of_the_tournament_is_kept(world: &mut WebWorld, name: String) {
    let mark = field_of(world, &name, "etag").cloned();
    world.kept_mut::<MarksKept>().0.insert(name, mark);
}

#[then(expr = "the tournament {string} says the mark it said before")]
async fn the_tournament_says_the_mark_it_said_before(world: &mut WebWorld, name: String) {
    let before = world
        .kept::<MarksKept>()
        .and_then(|MarksKept(marks)| marks.get(&name).cloned())
        .flatten();
    assert_eq!(field_of(world, &name, "etag").cloned(), before);
}

#[then(expr = "the tournament {string} says another mark than it said before")]
async fn the_tournament_says_another_mark(world: &mut WebWorld, name: String) {
    let before = world
        .kept::<MarksKept>()
        .and_then(|MarksKept(marks)| marks.get(&name).cloned())
        .flatten()
        .expect("No mark was kept.");
    assert_ne!(field_of(world, &name, "etag"), Some(&before));
}

#[then(expr = "the tournament {string} says where the API tells of it")]
async fn the_tournament_says_where_the_api_tells_of_it(world: &mut WebWorld, name: String) {
    let id = tournament_id_of(world, &name);
    let href = format!(
        "/api/v1/tournaments/{}",
        id.strip_prefix("tournament/").unwrap_or(&id)
    );
    assert_eq!(field_of(world, &name, "href"), Some(&json!(href)));
}

#[then(expr = "the tournament {string} says where it is found")]
async fn the_tournament_says_where_it_is_found(world: &mut WebWorld, name: String) {
    let address = &world
        .tournaments
        .get(&name)
        .unwrap_or_else(|| panic!("No tournament called {name} was made."))
        .address;
    assert_eq!(
        field_of(world, &name, "uri"),
        Some(&json!(format!("/{address}")))
    );
}

// Two steps for each kind.
#[then(regex = r#"^the tournament "([^"]*)" says it is (not )?(national|international)$"#)]
async fn the_tournament_says_it_is_of_a_kind(
    world: &mut WebWorld,
    name: String,
    not: String,
    kind: String,
) {
    assert_eq!(field_of(world, &name, &kind), Some(&json!(not.is_empty())));
}

#[then(expr = "the API says there are {int} tournaments in all")]
async fn there_are_tournaments_in_all(world: &mut WebWorld, total: i64) {
    assert_eq!(answered(world).field("total"), Some(&json!(total)));
}

#[then(expr = "the API says the next page is {int}")]
async fn the_next_page_is(world: &mut WebWorld, page: i64) {
    assert_eq!(answered(world).field("next"), Some(&json!(page)));
}

#[then("the API says there is no next page")]
async fn there_is_no_next_page(world: &mut WebWorld) {
    // Said as null, and not left out.
    assert_eq!(answered(world).field("next"), Some(&Value::Null));
}

#[then(expr = "the API says the page size is {int}")]
async fn the_page_size_is(world: &mut WebWorld, size: i64) {
    assert_eq!(answered(world).field("pageSize"), Some(&json!(size)));
}

#[then("the API gives a mark of its answer")]
async fn the_api_gives_a_mark_of_its_answer(world: &mut WebWorld) {
    let mark = header_of(answered(world), "etag");
    assert!(
        regex::Regex::new(r#"^"[^"]+"$"#)
            .expect("the pattern")
            .is_match(mark),
        "{mark}"
    );
}

#[then("the API says when its answer last changed")]
async fn the_api_says_when_its_answer_last_changed(world: &mut WebWorld) {
    let date = header_of(answered(world), "last-modified");
    assert!(
        jiff::fmt::rfc2822::parse(date).is_ok(),
        "The API's date was not a date: {date}"
    );
}

#[then("the API says nothing of when its answer last changed")]
async fn the_api_says_nothing_of_when_its_answer_last_changed(world: &mut WebWorld) {
    assert_eq!(answered(world).header("last-modified"), None);
}

#[then("the API says the answer is for the app to keep and to check before it uses it")]
async fn the_answer_is_for_the_app_to_keep(world: &mut WebWorld) {
    assert_eq!(
        answered(world).header("cache-control"),
        Some("private, no-cache")
    );
}
