//! What a reader asks of the website's own interface for a tournament, a competition or a team
//! found by an address, and a change sent to that address, which is not taken there
//! (`tournament_at_address.feature`). The change a scenario builds is sent to the interface for apps
//! as well (`tournament_details.steps.rs`), so it is kept where both can read it.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, told};
use crate::support::world::WebWorld;

fn at(address: &str) -> String {
    format!("/api/site/tournaments/at/{address}")
}

// ---- Asking

#[when(expr = "the form to change the tournament at {string} is asked for")]
async fn the_form_to_change_the_tournament_at_is_asked_for(world: &mut WebWorld, address: String) {
    asked_as_caller(world, &at(&address)).await;
}

#[when(expr = "the page of the tournament at {string} is asked for")]
async fn the_page_of_the_tournament_at_is_asked_for(world: &mut WebWorld, address: String) {
    asked_as_caller(world, &format!("{}/page", at(&address))).await;
}

#[when(expr = "the events of the tournament at {string} are asked for")]
async fn the_events_of_the_tournament_at_are_asked_for(world: &mut WebWorld, address: String) {
    asked_as_caller(world, &format!("{}/events", at(&address))).await;
}

#[when(expr = "the page of the competition {string} of the tournament at {string} is asked for")]
async fn the_page_of_the_competition_is_asked_for(
    world: &mut WebWorld,
    slug: String,
    address: String,
) {
    asked_as_caller(world, &format!("{}/competitions/{slug}/page", at(&address))).await;
}

#[when(expr = "the page of the team {string} of the tournament at {string} is asked for")]
async fn the_page_of_the_team_is_asked_for(world: &mut WebWorld, slug: String, address: String) {
    asked_as_caller(world, &format!("{}/teams/{slug}/page", at(&address))).await;
}

// ---- What is answered

// What a feature calls a thing the answer says, and what the answer calls it.
const SAID: [(&str, &str); 11] = [
    ("name", "name"),
    ("address", "address"),
    ("sport", "sport"),
    ("country", "country"),
    ("kind", "kind"),
    ("slug", "slug"),
    ("starting day", "starts"),
    ("finishing day", "finishes"),
    ("short name", "shortName"),
    ("reader's part", "part"),
    ("tournament's address", "tournamentAddress"),
];

fn called(names: &[(&str, &'static str)], what: &str) -> &'static str {
    names
        .iter()
        .find(|(name, _)| *name == what)
        .unwrap_or_else(|| panic!("The specs do not know the {what}."))
        .1
}

#[then(
    regex = r#"^the website says the (name|address|sport|country|kind|slug|starting day|finishing day|short name|reader's part|tournament's address) is "([^"]*)"$"#
)]
async fn the_website_says_the_thing_is(world: &mut WebWorld, what: String, value: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        answer.field(called(&SAID, &what)),
        Some(&Value::String(value)),
        "{}",
        answer.body
    );
}

fn flag(world: &WebWorld, field: &str) -> Option<Value> {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    answer.field(field).cloned()
}

fn flag_is(world: &WebWorld, field: &str, expected: bool) {
    assert_eq!(
        flag(world, field),
        Some(Value::Bool(expected)),
        "{}",
        answered(world).body
    );
}

#[then(regex = r"^the website says it is (not )?played by teams$")]
async fn the_website_says_it_is_played_by_teams(world: &mut WebWorld, not: String) {
    flag_is(world, "playedByTeams", not.is_empty());
}

#[then(regex = r"^the website says the reader may( not)? delete it$")]
async fn the_website_says_the_reader_may_delete_it(world: &mut WebWorld, not: String) {
    flag_is(world, "mayDelete", not.is_empty());
}

#[then(regex = r"^the website says it is (not )?played as Advantage$")]
async fn the_website_says_it_is_played_as_advantage(world: &mut WebWorld, not: String) {
    flag_is(world, "advantage", not.is_empty());
}

#[then(regex = r"^the website says the competition has (no )?games$")]
async fn the_website_says_the_competition_has_games(world: &mut WebWorld, none: String) {
    flag_is(world, "hasGames", none.is_empty());
}

#[then(regex = r"^the website says the reader (does not manage|manages) the tournament$")]
async fn the_website_says_the_reader_manages_the_tournament(world: &mut WebWorld, which: String) {
    flag_is(world, "manages", which == "manages");
}

// ---- The events

fn kinds_of_events(world: &WebWorld) -> Vec<Value> {
    list_of(world, "events")
        .iter()
        .map(|each| each.get("kind").cloned().unwrap_or(Value::Null))
        .collect()
}

#[then(expr = "the first event is of the kind {string}")]
async fn the_first_event_is_of_the_kind(world: &mut WebWorld, kind: String) {
    let kinds = kinds_of_events(world);
    assert_eq!(kinds.first(), Some(&Value::String(kind)), "{kinds:?}");
}

#[then(expr = "the event of the kind {string} comes after the event of the kind {string}")]
async fn the_event_of_the_kind_comes_after(world: &mut WebWorld, later: String, earlier: String) {
    let kinds = kinds_of_events(world);
    let one = kinds.iter().position(|each| *each == earlier.as_str());
    let other = kinds.iter().position(|each| *each == later.as_str());
    let (Some(one), Some(other)) = (one, other) else {
        panic!(
            "Both are not there: {}",
            kinds
                .iter()
                .map(|kind| kind.as_str().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(", ")
        );
    };
    assert!(one < other, "\"{later}\" is not after \"{earlier}\".");
}

// ---- Changing a tournament

/// What the manager says is different, kept beside the world rather than on it, which every
/// scenario in `specs/web` shares.
#[derive(Debug, Default)]
pub struct Changes(pub Map<String, Value>);

const AS_CHANGED: [(&str, &str); 5] = [
    ("name", "name"),
    ("sport", "sport"),
    ("country", "country"),
    ("starting day", "starts"),
    ("finishing day", "finishes"),
];

#[given(
    regex = r#"^the change is to the (name|sport|country|starting day|finishing day) "([^"]*)"$"#
)]
async fn the_change_is_to_the(world: &mut WebWorld, what: String, value: String) {
    world
        .kept_mut::<Changes>()
        .0
        .insert(called(&AS_CHANGED, &what).to_owned(), Value::String(value));
}

// What the form sends is everything the tournament is, said again, so the whole of what the
// background made is said here and what the scenario changed is put over it.
fn as_made() -> Map<String, Value> {
    match json!({
        "name": "Spring Open",
        "starts": "2026-10-03",
        "finishes": "2026-10-05",
        "format": "Standard",
        "sport": "ac",
        "country": "au",
        "region": "vic",
        "levelTestsDrawn": false,
        "national": false,
        "international": false,
    }) {
        Value::Object(made) => made,
        other => unreachable!("{other} was written as an object"),
    }
}

#[given(expr = "the tournament at {string} is changed")]
#[when(expr = "the tournament at {string} is changed")]
async fn the_tournament_at_is_changed(world: &mut WebWorld, address: String) {
    let mut body = as_made();
    body.extend(world.kept_mut::<Changes>().0.clone());
    told(world, Method::PUT, &at(&address), Some(Value::Object(body))).await;
}

// A route that takes only some methods answers the rest as it answers an address with nothing at
// it, and says nothing more.
#[then("the website says nothing is at that address")]
async fn the_website_says_nothing_is_at_that_address(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.status, 404, "{}", answer.body);
}
