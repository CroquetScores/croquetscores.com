//! What a manager, or an app with their key, changes of a tournament's competitions through the
//! API, and the names of the website's competitions it asks for (`competition_changes.feature`).
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_site_competitions_competitions::count_called;
use crate::api_v1_api_of_apps::{bare, told};
use crate::support::browsing::ids::part_of;
use crate::support::world::WebWorld;

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn competition_part(world: &WebWorld, tournament: &str, competition: &str) -> String {
    let id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."));
    part_of(id).to_owned()
}

fn competitions_at(world: &WebWorld, tournament: &str) -> String {
    format!(
        "/api/v1/tournaments/{}/competitions",
        bare(world, tournament)
    )
}

// Where the website's own pages asked before the API was asked.
fn where_they_were(world: &WebWorld, tournament: &str) -> String {
    format!(
        "/api/site/tournaments/{}/competitions",
        bare(world, tournament)
    )
}

// ---- The names

#[when(expr = "the names of competitions for {string} are asked for")]
async fn the_names_of_competitions_for_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = format!(
        "/api/v1/tournaments/{}/competition-names",
        bare(world, &tournament)
    );
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "the names of competitions for {string} are asked for at the address they were at")]
async fn the_names_of_competitions_are_asked_for_where_they_were(
    world: &mut WebWorld,
    tournament: String,
) {
    let path = format!(
        "/api/site/tournaments/{}/competition-names",
        bare(world, &tournament)
    );
    asked_as_caller(world, &path).await;
}

#[then(expr = "the names offered hold {string}")]
async fn the_names_offered_hold(world: &mut WebWorld, name: String) {
    assert!(
        list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is not there."
    );
}

#[then(expr = "the names offered do not hold {string}")]
async fn the_names_offered_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is there."
    );
}

#[then(expr = "the names offered hold {string} once")]
async fn the_names_offered_hold_once(world: &mut WebWorld, name: String) {
    let names = list_of(world, "names");
    assert_eq!(
        names.iter().filter(|each| **each == name.as_str()).count(),
        1,
        "{names:?}"
    );
}

// ---- Changing a competition

/// What the manager is about to change a competition to, kept beside the world rather than on
/// it, which every scenario in `specs/web` shares.
#[derive(Debug)]
struct Change {
    name: Option<String>,
    best_of: i64,
    rounds: i64,
    kind: Option<String>,
}

impl Default for Change {
    fn default() -> Self {
        Self {
            name: None,
            best_of: 1,
            rounds: 1,
            kind: None,
        }
    }
}

#[given(expr = "the competition is to be called {string}")]
async fn the_competition_is_to_be_called(world: &mut WebWorld, name: String) {
    world.kept_mut::<Change>().name = Some(name);
}

#[given(expr = "each match is to be the best of {int}")]
async fn each_match_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world.kept_mut::<Change>().best_of = best_of;
}

#[given(expr = "each two players are to play {int} matches")]
async fn each_two_players_are_to_play_matches(world: &mut WebWorld, rounds: i64) {
    world.kept_mut::<Change>().rounds = rounds;
}

// The change sent to `path` with `method`, which the API and the address it was at differ in.
async fn change(world: &mut WebWorld, method: Method, path: &str, called: &str) {
    let change = world.kept_mut::<Change>();
    let body = json!({
        "kind": "block",
        "name": change.name.as_deref().unwrap_or(called),
        "bestOf": change.best_of,
        "rounds": change.rounds,
    });
    told(world, method, path, Some(body)).await;
}

#[given(regex = r"^the competition is to be made an? (block|knockout|Swiss)$")]
async fn the_competition_is_to_be_made_a(world: &mut WebWorld, kind: String) {
    world.kept_mut::<Change>().kind = Some(kind.to_lowercase());
}

// The body a change of kind sends, as the dialog sends it: a knockout with a draw of eight places,
// each round the best of 1, as adding one begins it, and a block or a Swiss as a change says it.
async fn change_kind(world: &mut WebWorld, method: Method, path: &str, called: &str) {
    let change = world.kept_mut::<Change>();
    let name = change.name.as_deref().unwrap_or(called);
    let body = match change.kind.as_deref().unwrap_or("swiss") {
        "knockout" => json!({
            "kind": "knockout",
            "name": name,
            "places": 8,
            "rounds": [1, 1, 1],
        }),
        kind => json!({
            "kind": kind,
            "name": name,
            "bestOf": change.best_of,
            "rounds": change.rounds,
        }),
    };
    told(world, method, path, Some(body)).await;
}

#[given(expr = "the kind of the competition {string} of {string} is changed")]
#[when(expr = "the kind of the competition {string} of {string} is changed")]
async fn the_kind_of_the_competition_of_is_changed(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = competitions_at(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    let path = format!("{at}/{part}/kind");
    change_kind(world, Method::POST, &path, &competition).await;
}

#[when(
    expr = "the kind of the competition {string} of {string} is changed at the address it was at"
)]
async fn the_kind_of_the_competition_is_changed_where_it_was(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = where_they_were(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    let path = format!("{at}/{part}/kind");
    change_kind(world, Method::PUT, &path, &competition).await;
}

#[given(expr = "the competition {string} of {string} is changed")]
#[when(expr = "the competition {string} of {string} is changed")]
async fn the_competition_of_is_changed(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = competitions_at(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    let path = format!("{at}/{part}/change");
    change(world, Method::POST, &path, &competition).await;
}

#[when(expr = "the competition {string} of {string} is changed at the address it was at")]
async fn the_competition_is_changed_where_it_was(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = where_they_were(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    change(world, Method::PUT, &format!("{at}/{part}"), &competition).await;
}

#[when("a competition that is not there is changed")]
async fn a_competition_that_is_not_there_is_changed(world: &mut WebWorld) {
    let at = competitions_at(world, "Spring Open");
    let path = format!("{at}/{NOBODY}/change");
    change(world, Method::POST, &path, "Nothing Here").await;
}

/// What the manager is about to say, as it was typed, kept beside the world rather than on it,
/// which every scenario in `specs/web` shares.
#[derive(Debug, Default)]
struct ToSet(Map<String, Value>);

#[given(
    regex = r#"^the carry forward to set is "([^"]*)" for the (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
async fn the_carry_forward_to_set_is(world: &mut WebWorld, typed: String, count: String) {
    world
        .kept_mut::<ToSet>()
        .0
        .insert(count_called(&count).to_owned(), Value::String(typed));
}

// Where the carry forward of `player` is, under the competitions at `at`.
fn carry_forward_at(
    world: &WebWorld,
    at: &str,
    player: &str,
    competition: &str,
    tournament: &str,
) -> String {
    let entered = world
        .entered
        .get(&within(&within(tournament, competition), player))
        .unwrap_or_else(|| panic!("{player} is not in {competition}."));
    format!(
        "{at}/{}/players/{}/carry-forward",
        competition_part(world, tournament, competition),
        part_of(entered)
    )
}

#[given(expr = "the carry forward of {string} in {string} of {string} is changed")]
#[when(expr = "the carry forward of {string} in {string} of {string} is changed")]
async fn the_carry_forward_of_is_changed(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let at = competitions_at(world, &tournament);
    let path = carry_forward_at(world, &at, &player, &competition, &tournament);
    let body = world.kept_mut::<ToSet>().0.clone();
    told(world, Method::POST, &path, Some(Value::Object(body))).await;
}

#[when(
    expr = "the carry forward of {string} in {string} of {string} is changed at the address it was at"
)]
async fn the_carry_forward_is_changed_where_it_was(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let at = where_they_were(world, &tournament);
    let path = carry_forward_at(world, &at, &player, &competition, &tournament);
    let body = world.kept_mut::<ToSet>().0.clone();
    told(world, Method::PUT, &path, Some(Value::Object(body))).await;
}
