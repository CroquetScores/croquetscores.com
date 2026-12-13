//! What is done to tournament players by asking (`tournament_player_actions.feature`), asked as the
//! website's page or an app asks: a plain request with no body, signed in by a session, a key or
//! neither, as the scenario chose. The TypeScript is
//! `specs/web/api/v1/tournament-player-actions/tournamentPlayerActions.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::world::WebWorld;

fn action_of(what: &str) -> &'static str {
    match what {
        "moved up" => "up",
        "moved down" => "down",
        "archived" => "archive",
        "restored" => "restore",
        other => panic!("{other} is not something done to a player."),
    }
}

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

// Each part of the address by the part of its id after its kind.
fn address_of(world: &WebWorld, name: &str, tournament: &str, action: &str, api: &str) -> String {
    let id = world
        .players
        .get(&within(tournament, name))
        .unwrap_or_else(|| panic!("No player called {name}."));
    format!(
        "{api}/tournaments/{}/players/{}/{action}",
        bare(world, tournament),
        part_of(id)
    )
}

#[given(
    regex = r#"^the tournament player "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
#[when(
    regex = r#"^the tournament player "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
async fn the_tournament_player_is_acted_on(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    what: String,
) {
    let path = address_of(world, &name, &tournament, action_of(&what), "/api/v1");
    told(world, Method::POST, &path, None).await;
}

#[given(
    regex = r#"^the tournament player "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored) at the address it was at$"#
)]
#[when(
    regex = r#"^the tournament player "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored) at the address it was at$"#
)]
async fn the_tournament_player_is_acted_on_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    what: String,
) {
    let path = address_of(world, &name, &tournament, action_of(&what), "/api/site");
    told(world, Method::POST, &path, None).await;
}

// What the website's own page lists, which is how a manager sees them.
#[when(expr = "the tournament players of {string} are listed to the caller")]
async fn the_tournament_players_are_listed(world: &mut WebWorld, tournament: String) {
    let path = format!("/api/site/tournaments/{}/players", bare(world, &tournament));
    listed_to_the_caller(world, &path, "The site would not list them.").await;
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("players")
        .and_then(Value::as_array)
        .expect("The site listed no players.")
}

#[then(expr = "the first tournament player the site lists is {string}")]
async fn the_first_tournament_player_listed_is(world: &mut WebWorld, name: String) {
    assert_eq!(
        listed(world).first().and_then(|first| first.get("name")),
        Some(&json!(name))
    );
}

#[then(regex = r#"^the site lists the tournament player "([^"]*)" as (archived|not archived)$"#)]
async fn the_site_lists_the_tournament_player_as(
    world: &mut WebWorld,
    name: String,
    state: String,
) {
    let found = listed(world)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
        .unwrap_or_else(|| panic!("{name} is not listed."));
    assert_eq!(found.get("archived"), Some(&json!(state == "archived")));
}
