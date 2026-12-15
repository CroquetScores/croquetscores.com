//! A tournament's teams added and changed through the API (`tournament_teams.feature`), asked
//! as the website's page or an app asks: a plain request, signed in by a session, a key or
//! neither, as the scenario chose.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::world::{MadeTeam, WebWorld};

/// Where the teams of the tournament the scenario calls `tournament` are, in the API `api`.
///
/// # Panics
///
/// Where the scenario made no tournament called that.
pub fn teams_at(world: &WebWorld, tournament: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/teams", bare(world, tournament))
}

// A short name is what a team is known by beside its name, here its first three letters in
// capitals as the scenarios that make teams otherwise do.
fn short_name_of(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

fn body_of(name: &str) -> Value {
    json!({ "name": name, "shortName": short_name_of(name) })
}

#[given(expr = "the team {string} is added to {string}")]
#[when(expr = "the team {string} is added to {string}")]
async fn the_team_is_added(world: &mut WebWorld, name: String, tournament: String) {
    let path = teams_at(world, &tournament, "/api/v1");
    let answer = told(world, Method::POST, &path, Some(body_of(&name))).await;
    // Known by its name within its tournament, as the teams a scenario says are already there
    // are, so that what asks about it can name it.
    if answer.status == 201 {
        world.teams.insert(
            within(&tournament, &name),
            MadeTeam {
                id: said_as_text(answer.field("id")),
                short_name: short_name_of(&name),
            },
        );
    }
}

#[when(expr = "the team {string} is added to {string} at the address it was at")]
async fn the_team_is_added_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    let path = teams_at(world, &tournament, "/api/site");
    told(world, Method::POST, &path, Some(body_of(&name))).await;
}

// What the website's own page lists, which is how a manager sees them.
#[when(expr = "the teams of {string} are listed to the caller")]
async fn the_teams_are_listed(world: &mut WebWorld, tournament: String) {
    let path = teams_at(world, &tournament, "/api/site");
    listed_to_the_caller(world, &path, "The site would not list the teams.").await;
}

#[then("the API says the id of the team")]
async fn the_api_says_the_id_of_the_team(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("team/"), "{id}");
}

fn lists(world: &WebWorld, field: &str, name: &str) -> bool {
    answered(world)
        .field(field)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("The site listed no {field}."))
        .iter()
        .any(|each| each.get("name") == Some(&json!(name)))
}

#[then(expr = "the site lists the team {string}")]
async fn the_site_lists_the_team(world: &mut WebWorld, name: String) {
    assert!(lists(world, "teams", &name), "{name} is not listed.");
}

// The team by the part of its id after "team/", as a scenario knows it by its name within its
// tournament.
fn team_at(world: &WebWorld, team: &str, tournament: &str, api: &str) -> String {
    let found = world
        .teams
        .get(&within(tournament, team))
        .unwrap_or_else(|| panic!("No team called {team}."));
    let part = found
        .id
        .split_once('/')
        .map_or(found.id.as_str(), |(_, part)| part);
    format!("{}/{part}", teams_at(world, tournament, api))
}

#[given(expr = "the player {string} is added to the team {string} of {string}")]
#[when(expr = "the player {string} is added to the team {string} of {string}")]
async fn the_player_is_added_to_the_team(
    world: &mut WebWorld,
    name: String,
    team: String,
    tournament: String,
) {
    let path = format!("{}/players", team_at(world, &team, &tournament, "/api/v1"));
    // Said with whatever the scenario said the next player is to be, as the dialog sends it.
    let mut said = json!({ "name": name });
    for (field, value) in &world.of_the_next_player {
        said[field] = value.clone();
    }
    told(world, Method::POST, &path, Some(said)).await;
}

#[when(
    expr = "the player {string} is added to the team {string} of {string} at the address it was at"
)]
async fn the_player_is_added_to_the_team_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/players",
        team_at(world, &team, &tournament, "/api/site")
    );
    told(world, Method::POST, &path, Some(json!({ "name": name }))).await;
}

#[when(expr = "the players of the team {string} of {string} are listed to the caller")]
async fn the_players_of_the_team_are_listed(
    world: &mut WebWorld,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/players",
        team_at(world, &team, &tournament, "/api/site")
    );
    listed_to_the_caller(world, &path, "The site would not list the players.").await;
}

#[then("the API says the id of the team player")]
async fn the_api_says_the_id_of_the_team_player(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("team-player/"), "{id}");
}

#[then(expr = "the site lists the team player {string}")]
async fn the_site_lists_the_team_player(world: &mut WebWorld, name: String) {
    assert!(lists(world, "players", &name), "{name} is not listed.");
}
