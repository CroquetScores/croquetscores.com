//! A tournament's players added through the API (`tournament_players.feature`), asked as the
//! website's page or an app asks: a plain request, signed in by a session, a key or neither, as
//! the scenario chose. Listing them, and the steps that say what a manager sees, are in
//! `tournament_player_actions.steps.rs`. The TypeScript was
//! `specs/web/api/v1/tournament-players/tournamentPlayers.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{Answer, answered, said_as_text, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::world::WebWorld;

fn players_at(world: &WebWorld, tournament: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/players", bare(world, tournament))
}

// Asked with whatever the scenario said the next player is to be, as the player dialog sends it.
async fn add(world: &mut WebWorld, name: &str, tournament: &str, api: &str) -> Answer {
    let path = players_at(world, tournament, api);
    let mut body = serde_json::Map::new();
    body.insert("name".to_owned(), json!(name));
    for (field, value) in &world.of_the_next_player {
        body.insert(field.clone(), value.clone());
    }
    told(world, Method::POST, &path, Some(Value::Object(body))).await
}

#[given(expr = "the player {string} is added to {string}")]
#[when(expr = "the player {string} is added to {string}")]
async fn the_player_is_added(world: &mut WebWorld, name: String, tournament: String) {
    let answer = add(world, &name, &tournament, "/api/v1").await;
    // Known by its name within its tournament, as the players a scenario says are already there
    // are, so that what asks about it can name it.
    if answer.status == 201 {
        world
            .players
            .insert(within(&tournament, &name), said_as_text(answer.field("id")));
    }
}

#[when(expr = "the player {string} is added to {string} at the address it was at")]
async fn the_player_is_added_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    add(world, &name, &tournament, "/api/site").await;
}

#[then("the API says the id of the tournament player")]
async fn the_api_says_the_id_of_the_tournament_player(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("tournament-player/"), "{id}");
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("players")
        .and_then(Value::as_array)
        .expect("The site listed no players.")
}

fn named<'a>(world: &'a WebWorld, name: &str) -> Option<&'a Value> {
    listed(world)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
}

#[then(expr = "the site lists the tournament player {string}")]
async fn the_site_lists_the_tournament_player(world: &mut WebWorld, name: String) {
    assert!(named(world, &name).is_some(), "{name} is not listed.");
}

#[then(expr = "the site lists the tournament player {string} as representing {string}")]
async fn the_site_lists_the_tournament_player_as_representing(
    world: &mut WebWorld,
    name: String,
    representing: String,
) {
    let found = named(world, &name).unwrap_or_else(|| panic!("{name} is not listed."));
    assert_eq!(found.get("representing"), Some(&json!(representing)));
}
