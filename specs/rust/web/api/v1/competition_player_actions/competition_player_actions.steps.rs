//! What is done to a competition's player by asking (`competition_player_actions.feature`), asked as
//! the website's page or an app asks: a plain request with no body, signed in by a session, a key
//! or neither, as the scenario chose. The TypeScript is
//! `specs/web/api/v1/competition-player-actions/competitionPlayerActions.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::Value;

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::control::encoded;
use crate::support::world::WebWorld;

fn action_of(what: &str) -> &'static str {
    match what {
        "moved up" => "up",
        "moved down" => "down",
        "withdrawn" => "withdraw",
        "taken back into the competition" => "unwithdraw",
        "removed" => "remove",
        _ => unreachable!("the step's pattern allows no other"),
    }
}

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

// The tournament, the competition and the player, each by the part of its id after its kind.
fn address_of(
    world: &WebWorld,
    player: &str,
    competition: &str,
    tournament: &str,
    action: &str,
    api: &str,
) -> String {
    let competition_id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition {competition}."));
    let player_id = world
        .entered
        .get(&within(&within(tournament, competition), player))
        .unwrap_or_else(|| panic!("{player} was not entered."));
    format!(
        "{api}/tournaments/{}/competitions/{}/players/{}/{action}",
        bare(world, tournament),
        part_of(competition_id),
        part_of(player_id)
    )
}

#[given(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|withdrawn|taken back into the competition|removed)$"#
)]
#[when(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|withdrawn|taken back into the competition|removed)$"#
)]
async fn the_player_is(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let path = address_of(
        world,
        &player,
        &competition,
        &tournament,
        action_of(&what),
        "/api/v1",
    );
    told(world, Method::POST, &path, None).await;
}

#[when(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|withdrawn|taken back into the competition|removed) at the address it was at$"#
)]
async fn the_player_is_at_the_address_it_was_at(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let path = address_of(
        world,
        &player,
        &competition,
        &tournament,
        action_of(&what),
        "/api/site",
    );
    told(world, Method::POST, &path, None).await;
}

// The same, with the order of a bye said in the address as it was typed, which is how a caller
// sends one that is not a number.
#[when(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|withdrawn|taken back into the competition|removed) with the order "([^"]*)"$"#
)]
async fn the_player_is_with_the_order(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
    what: String,
    order: String,
) {
    let path = format!(
        "{}?order={}",
        address_of(
            world,
            &player,
            &competition,
            &tournament,
            action_of(&what),
            "/api/v1",
        ),
        encoded(&order)
    );
    told(world, Method::POST, &path, None).await;
}

// What the website's own page lists of a competition's players, which is how a manager sees them.
fn listed_players(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("players")
        .and_then(Value::as_array)
        .expect("The site listed no players.")
}

#[then(regex = r#"^the site lists "([^"]*)" as (withdrawn|not withdrawn)$"#)]
async fn the_site_lists_as(world: &mut WebWorld, name: String, state: String) {
    let found = listed_players(world)
        .iter()
        .find(|each| each.get("name").and_then(Value::as_str) == Some(name.as_str()))
        .unwrap_or_else(|| panic!("{name} is not listed."));
    assert_eq!(
        found.get("withdrawn"),
        Some(&Value::Bool(state == "withdrawn"))
    );
}

#[then("the site lists one player")]
async fn the_site_lists_one_player(world: &mut WebWorld) {
    assert_eq!(listed_players(world).len(), 1);
}

#[then(expr = "the site lists {int} players")]
async fn the_site_lists_players(world: &mut WebWorld, count: usize) {
    assert_eq!(listed_players(world).len(), count);
}
