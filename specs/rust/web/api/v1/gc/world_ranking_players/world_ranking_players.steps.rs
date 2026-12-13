//! The public API's list of the golf croquet world ranking players (`world_ranking_players.feature`),
//! asked as an app asks: plain requests, with the key as a bearer token when it has one. What the
//! answers about a page, a mark and a date say is read by the steps the tournaments' list already
//! has (`tournaments.steps.rs`), which are not about tournaments in how they read. The TypeScript is
//! `specs/web/api/v1/gc/world-ranking-players/worldRankingPlayers.steps.ts`.
use std::collections::HashMap;

use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{
    Headers, answered, asked, bearer, key_made, said_as_text, scene_of,
};
use crate::support::control::{Method, call};
use crate::support::http::client;
use crate::support::world::WebWorld;

fn list_path(more: &[(&str, &str)]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(more)
        .finish();
    if asks.is_empty() {
        "/api/v1/gc/world-ranking-players".to_owned()
    } else {
        format!("/api/v1/gc/world-ranking-players?{asks}")
    }
}

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

#[given("the golf croquet world ranking players are asked with that key")]
#[when("the golf croquet world ranking players are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    asked(world, &list_path(&[]), &headers).await;
}

// Asked for as a browser or a cache asks to see what an answer would be, which is a HEAD and says
// nothing but its headers.
#[when("the head of the golf croquet world ranking players is asked for with that key")]
async fn the_head_is_asked_for_with_that_key(world: &mut WebWorld) {
    let path = list_path(&[]);
    let mut request = client().head(format!("{}{path}", world.base_url));
    for (name, value) in with_that_key(world) {
        request = request.header(name, value);
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    assert_eq!(answer.status().as_u16(), 200);
}

#[given(expr = "the golf croquet world ranking players are asked for page {int} with that key")]
#[when(expr = "the golf croquet world ranking players are asked for page {int} with that key")]
async fn asked_for_a_page_with_that_key(world: &mut WebWorld, page: i64) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    let page = page.to_string();
    asked(world, &list_path(&[("page", &page)]), &headers).await;
}

#[when(expr = "the golf croquet world ranking players are asked for page {int} with no key")]
async fn asked_for_a_page_with_no_key(world: &mut WebWorld, page: i64) {
    let page = page.to_string();
    asked(world, &list_path(&[("page", &page)]), &[]).await;
}

#[when(expr = "the golf croquet world ranking players are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, &list_path(&[]), &bearer(&key)).await;
}

#[when(
    expr = "the golf croquet world ranking players are asked for page {int} with that key and a page size of {int}"
)]
async fn asked_for_a_page_with_a_page_size(world: &mut WebWorld, page: i64, size: i64) {
    let headers = with_that_key(world);
    let (page, size) = (page.to_string(), size.to_string());
    asked(
        world,
        &list_path(&[("page", &page), ("pageSize", &size)]),
        &headers,
    )
    .await;
}

#[when(
    expr = "the golf croquet world ranking players are asked for page {int} with that key and a page size of {string}"
)]
async fn asked_for_a_page_with_a_page_size_said(world: &mut WebWorld, page: i64, size: String) {
    let headers = with_that_key(world);
    let page = page.to_string();
    asked(
        world,
        &list_path(&[("page", &page), ("pageSize", &size)]),
        &headers,
    )
    .await;
}

#[when(expr = "the golf croquet world ranking players are asked for page {string} with that key")]
async fn asked_for_a_page_said(world: &mut WebWorld, page: String) {
    let headers = with_that_key(world);
    asked(world, &list_path(&[("page", &page)]), &headers).await;
}

#[when(
    expr = "the golf croquet world ranking players are asked for page {int} with that key changed since {string}"
)]
async fn asked_for_a_page_changed_since(world: &mut WebWorld, page: i64, moment: String) {
    let headers = with_that_key(world);
    let page = page.to_string();
    asked(
        world,
        &list_path(&[("page", &page), ("changedSince", &moment)]),
        &headers,
    )
    .await;
}

// With the mark of the first full answer, since a 304 repeats none, so a scenario that asks again
// more than once asks about the same thing.
#[when(
    expr = "the golf croquet world ranking players are asked again for page {int} with that key and the mark it gave"
)]
async fn asked_again_with_the_mark(world: &mut WebWorld, page: i64) {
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
    let page = page.to_string();
    asked(world, &list_path(&[("page", &page)]), &headers).await;
}

// What the scenario said is there, which the site's test control puts in the world rankings' table
// as an import would have left it. The id the site gave each is kept by name, since it is the
// site's and the scenario cannot say it.
#[derive(Default)]
struct IdsMade(HashMap<String, String>);

/// The id the site gave the golf croquet world ranking player the scenario calls `name`, or
/// `name from country` where two of one name are told apart by their country.
///
/// # Panics
///
/// Where the scenario made no golf croquet world ranking player called that.
pub fn id_of(world: &WebWorld, name: &str) -> String {
    world
        .kept::<IdsMade>()
        .and_then(|IdsMade(ids)| ids.get(name).cloned())
        .unwrap_or_else(|| panic!("No golf croquet world ranking player {name} was made."))
}

async fn made(world: &mut WebWorld, name: &str, world_ranking_id: u64, country: Option<&str>) {
    #[derive(serde::Deserialize)]
    struct Made {
        id: String,
    }
    let mut body = json!({ "sport": "gc", "name": name, "worldRankingId": world_ranking_id });
    if let Some(country) = country {
        body["country"] = json!(country);
    }
    let answer = call(Method::Post, "/world-ranking-players", Some(body)).await;
    assert_eq!(answer.status, 201, "{}", answer.body);
    let Made { id } = answer.json();
    let IdsMade(ids) = world.kept_mut::<IdsMade>();
    ids.insert(name.to_owned(), id.clone());
    // Two players of one name are told apart by their country.
    if let Some(country) = country {
        ids.insert(format!("{name} from {country}"), id);
    }
}

// From England unless the scenario says, which is where most of the list is from and which a
// scenario that does not mind says nothing of.
#[given(
    regex = r#"^the golf croquet world ranking player "([^"]*)" with the world ranking number (\d+)(?: from "([^"]*)")?$"#
)]
async fn the_world_ranking_player_with_the_number(
    world: &mut WebWorld,
    name: String,
    number: u64,
    country: String,
) {
    // A country left unsaid arrives empty, and is none, as JavaScript's test of one that is there
    // takes it.
    let country = (!country.is_empty()).then_some(country.as_str());
    made(world, &name, number, country).await;
}

#[given(expr = "{int} golf croquet world ranking players")]
async fn world_ranking_players(world: &mut WebWorld, count: u64) {
    for each in 1..=count {
        made(world, &format!("Player {each}"), each, None).await;
    }
}

#[given(expr = "the golf croquet world ranking player {string} is archived")]
async fn the_world_ranking_player_is_archived(_world: &mut WebWorld, name: String) {
    let answer = call(
        Method::Post,
        "/world-ranking-players/archive",
        Some(json!({ "sport": "gc", "name": name })),
    )
    .await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}

#[given(expr = "the rankings give the golf croquet world ranking player {string} the number {int}")]
async fn the_rankings_give_the_number(_world: &mut WebWorld, name: String, number: i64) {
    let answer = call(
        Method::Post,
        "/world-ranking-players/renumber",
        Some(json!({ "sport": "gc", "name": name, "worldRankingId": number })),
    )
    .await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("worldRankingPlayers")
        .and_then(Value::as_array)
        .expect("The API listed no golf croquet world ranking players.")
}

fn named_in_list<'a>(world: &'a WebWorld, name: &str) -> &'a Value {
    listed(world)
        .iter()
        .find(|each| each.get("name").and_then(Value::as_str) == Some(name))
        .unwrap_or_else(|| panic!("{name} was not listed."))
}

/// What the field `field` of the golf croquet world ranking player `name` listed says, where it
/// says anything.
fn field_of<'a>(world: &'a WebWorld, name: &str, field: &str) -> Option<&'a Value> {
    named_in_list(world, name).get(field)
}

#[then(regex = r"^the golf croquet world ranking players listed are (.+)$")]
async fn the_world_ranking_players_listed_are(world: &mut WebWorld, names: String) {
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

#[then("no golf croquet world ranking players are listed")]
async fn no_world_ranking_players_are_listed(world: &mut WebWorld) {
    assert_eq!(listed(world), &Vec::<Value>::new());
}

#[then(expr = "the page lists {int} golf croquet world ranking players")]
async fn the_page_lists_world_ranking_players(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the API says there are {int} golf croquet world ranking players in all")]
async fn there_are_world_ranking_players_in_all(world: &mut WebWorld, total: i64) {
    assert_eq!(answered(world).field("total"), Some(&json!(total)));
}

fn place_of(place: &str) -> usize {
    ["first", "second", "third"]
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows")
}

#[then(
    regex = r#"^the (first|second|third) golf croquet world ranking player listed is "([^"]*)"$"#
)]
async fn the_world_ranking_player_listed_is(world: &mut WebWorld, place: String, name: String) {
    assert_eq!(
        listed(world)
            .get(place_of(&place))
            .and_then(|each| each.get("name")),
        Some(&Value::String(name))
    );
}

#[then(
    regex = r#"^the (first|second|third) golf croquet world ranking player listed is from "([^"]*)"$"#
)]
async fn the_world_ranking_player_listed_is_from(
    world: &mut WebWorld,
    place: String,
    country: String,
) {
    assert_eq!(
        listed(world)
            .get(place_of(&place))
            .and_then(|each| each.get("country")),
        Some(&Value::String(country + "x"))
    );
}

#[then(expr = "the golf croquet world ranking player {string} says its id")]
async fn says_its_id(world: &mut WebWorld, name: String) {
    assert_eq!(
        field_of(world, &name, "id"),
        Some(&Value::String(id_of(world, &name)))
    );
}

#[then(expr = "the golf croquet world ranking player {string} says its country is {string}")]
async fn says_its_country_is(world: &mut WebWorld, name: String, country: String) {
    assert_eq!(
        field_of(world, &name, "country"),
        Some(&Value::String(country))
    );
}

#[then(
    expr = "the golf croquet world ranking player {string} says its world ranking number is {int}"
)]
async fn says_its_world_ranking_number_is(world: &mut WebWorld, name: String, number: i64) {
    assert_eq!(
        field_of(world, &name, "worldRankingId"),
        Some(&json!(number))
    );
}

// Where the games are told of is the player's id without its kind, as a tournament's address is,
// so that the id is one segment of an address.
#[then(
    expr = "the golf croquet world ranking player {string} says where the API tells of its games"
)]
async fn says_where_the_api_tells_of_its_games(world: &mut WebWorld, name: String) {
    let id = id_of(world, &name);
    let part = id.strip_prefix("gc-world-ranking-id/").unwrap_or(&id);
    assert_eq!(
        field_of(world, &name, "games"),
        Some(&Value::String(format!(
            "/api/v1/gc/world-ranking-players/{part}/games"
        )))
    );
}

#[then(expr = "the golf croquet world ranking player {string} says it is not archived")]
async fn says_it_is_not_archived(world: &mut WebWorld, name: String) {
    // None said is not archived too, as JavaScript's loose equality with null takes it.
    let archived = field_of(world, &name, "archivedAt");
    assert!(matches!(archived, None | Some(Value::Null)), "{archived:?}");
}

// Said without the moment where the archiving was done by the site's own clock, which keeps
// running from the moment the scenario set it.
#[then(expr = "the golf croquet world ranking player {string} says it is archived")]
async fn says_it_is_archived(world: &mut WebWorld, name: String) {
    let archived = field_of(world, &name, "archivedAt");
    assert!(
        !matches!(archived, None | Some(Value::Null)),
        "{archived:?}"
    );
}

#[then(expr = "the golf croquet world ranking player {string} says it was archived at {string}")]
async fn says_it_was_archived_at(world: &mut WebWorld, name: String, moment: String) {
    assert_eq!(
        field_of(world, &name, "archivedAt"),
        Some(&Value::String(moment))
    );
}

#[then(expr = "the golf croquet world ranking player {string} says it last changed at {string}")]
async fn says_it_last_changed_at(world: &mut WebWorld, name: String, moment: String) {
    assert_eq!(
        field_of(world, &name, "changedAt"),
        Some(&Value::String(moment))
    );
}

/// The marks of the golf croquet world ranking players the scenario kept, by name.
#[derive(Default)]
struct MarksKept(HashMap<String, Option<Value>>);

/// The ids of the golf croquet world ranking players the scenario kept, by name.
#[derive(Default)]
struct IdsKept(HashMap<String, Option<Value>>);

#[then(expr = "the golf croquet world ranking player {string} says a mark of itself")]
async fn says_a_mark_of_itself(world: &mut WebWorld, name: String) {
    let mark = said_as_text(field_of(world, &name, "etag"));
    assert!(
        regex::Regex::new(r#"^"[^"]+"$"#)
            .expect("the pattern")
            .is_match(&mark),
        "{mark}"
    );
}

#[given(expr = "the mark of the golf croquet world ranking player {string} is kept")]
async fn the_mark_is_kept(world: &mut WebWorld, name: String) {
    let mark = field_of(world, &name, "etag").cloned();
    world.kept_mut::<MarksKept>().0.insert(name, mark);
}

#[then(expr = "the golf croquet world ranking player {string} says the mark it said before")]
async fn says_the_mark_it_said_before(world: &mut WebWorld, name: String) {
    let before = world
        .kept::<MarksKept>()
        .and_then(|MarksKept(marks)| marks.get(&name).cloned())
        .flatten();
    assert_eq!(field_of(world, &name, "etag").cloned(), before);
}

#[then(
    expr = "the golf croquet world ranking player {string} says another mark than it said before"
)]
async fn says_another_mark_than_it_said_before(world: &mut WebWorld, name: String) {
    let before = world
        .kept::<MarksKept>()
        .and_then(|MarksKept(marks)| marks.get(&name).cloned())
        .flatten()
        .expect("No mark was kept.");
    assert_ne!(field_of(world, &name, "etag"), Some(&before));
}

#[given(expr = "the id of the golf croquet world ranking player {string} is kept")]
async fn the_id_is_kept(world: &mut WebWorld, name: String) {
    let id = field_of(world, &name, "id").cloned();
    world.kept_mut::<IdsKept>().0.insert(name, id);
}

#[then(expr = "the golf croquet world ranking player {string} says the id it said before")]
async fn says_the_id_it_said_before(world: &mut WebWorld, name: String) {
    let before = world
        .kept::<IdsKept>()
        .and_then(|IdsKept(ids)| ids.get(&name).cloned())
        .flatten();
    assert_eq!(field_of(world, &name, "id").cloned(), before);
}
