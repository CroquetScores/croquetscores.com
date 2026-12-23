//! What is done to a competition by asking (`competition_actions.feature`), asked as the website's
//! page or an app asks: a plain request with no body, signed in by a session, a key or neither, as
//! the scenario chose.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::Value;

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::browsing::ordinals::ordinal as ordinal_of;
use crate::support::running::control::encoded;
use crate::support::world::WebWorld;

fn action_of(done: &str) -> &'static str {
    match done {
        "moved up" => "up",
        "moved down" => "down",
        "archived" => "archive",
        "restored" => "restore",
        _ => unreachable!("the step's pattern allows no other"),
    }
}

// The tournament and the competition, each by the part of its id after its kind.
fn address_of(
    world: &WebWorld,
    competition: &str,
    tournament: &str,
    action: &str,
    api: &str,
) -> String {
    let id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."));
    let part = id.split_once('/').map_or(id.as_str(), |(_, part)| part);
    format!(
        "{api}/tournaments/{}/competitions/{part}/{action}",
        bare(world, tournament)
    )
}

#[given(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
#[when(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
async fn the_competition_is(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    done: String,
) {
    let path = address_of(
        world,
        &competition,
        &tournament,
        action_of(&done),
        "/api/v1",
    );
    told(world, Method::POST, &path, None).await;
}

#[when(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored) at the address it was at$"#
)]
async fn the_competition_is_at_the_address_it_was_at(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    done: String,
) {
    let path = address_of(
        world,
        &competition,
        &tournament,
        action_of(&done),
        "/api/site",
    );
    told(world, Method::POST, &path, None).await;
}

// The address that puts the competition in a place, with the place as it was typed, or none.
fn move_of(world: &WebWorld, competition: &str, tournament: &str, place: Option<&str>) -> String {
    let address = address_of(world, competition, tournament, "move", "/api/v1");
    match place {
        Some(place) => format!("{address}?place={}", encoded(place)),
        None => address,
    }
}

#[given(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#
)]
#[when(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#
)]
async fn the_competition_is_put_in_the_place(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    ordinal: String,
) {
    let place = (ordinal_of(&ordinal) + 1).to_string();
    let path = move_of(world, &competition, &tournament, Some(&place));
    told(world, Method::POST, &path, None).await;
}

#[when(expr = "the competition {string} of {string} is put in the place {string}")]
async fn the_competition_is_put_in_the_place_written(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    place: String,
) {
    let path = move_of(world, &competition, &tournament, Some(&place));
    told(world, Method::POST, &path, None).await;
}

#[when(expr = "the competition {string} of {string} is put in no place")]
async fn the_competition_is_put_in_no_place(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = move_of(world, &competition, &tournament, None);
    told(world, Method::POST, &path, None).await;
}

fn competitions_read(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("competitions")
        .and_then(Value::as_array)
        .expect("The tournament read lists no competitions.")
}

#[then(regex = r#"^the (first|second) competition read is "([^"]*)"$"#)]
async fn the_competition_read_is(world: &mut WebWorld, place: String, name: String) {
    let at = usize::from(place != "first");
    let found = competitions_read(world)
        .get(at)
        .and_then(|each| each.get("name"));
    assert_eq!(found, Some(&Value::String(name)));
}

#[then("the tournament read lists one competition")]
async fn the_tournament_read_lists_one_competition(world: &mut WebWorld) {
    assert_eq!(competitions_read(world).len(), 1);
}

#[then("the tournament read lists two competitions")]
async fn the_tournament_read_lists_two_competitions(world: &mut WebWorld) {
    assert_eq!(competitions_read(world).len(), 2);
}
