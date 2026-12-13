//! A tournament's tests added through the API (`tournament_tests.feature`), asked as the website's
//! page or an app asks: a plain request, signed in by a session, a key or neither, as the scenario
//! chose. The TypeScript is `specs/web/api/v1/tournament-tests/tournamentTests.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::world::WebWorld;

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

fn team_of(world: &WebWorld, team: &str, tournament: &str) -> String {
    let found = world
        .teams
        .get(&within(tournament, team))
        .unwrap_or_else(|| panic!("No team called {team}."));
    part_of(&found.id).to_owned()
}

fn tests_at(world: &WebWorld, tournament: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/tests", bare(world, tournament))
}

// A one-day test, played on the day the tournament starts, of one match, as the test dialog sends
// the smallest.
fn body_of(world: &WebWorld, first: &str, second: &str, tournament: &str) -> Value {
    let starts = said_as_text(
        world
            .tournaments
            .get(tournament)
            .and_then(|made| made.request.get("starts")),
    );
    let day: String = starts.chars().take(10).collect();
    let team = |name: &str| {
        if name.is_empty() {
            String::new()
        } else {
            team_of(world, name, tournament)
        }
    };
    json!({
        "firstTeam": team(first),
        "secondTeam": team(second),
        "starts": day,
        "finishes": day,
        "expectedMatches": 1,
        "bestOf": 1,
        "group": "",
    })
}

#[given(expr = "the test between {string} and {string} is added to {string}")]
#[when(expr = "the test between {string} and {string} is added to {string}")]
async fn the_test_is_added(
    world: &mut WebWorld,
    first: String,
    second: String,
    tournament: String,
) {
    let path = tests_at(world, &tournament, "/api/v1");
    let body = body_of(world, &first, &second, &tournament);
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(
    expr = "the test between {string} and {string} is added to {string} at the address it was at"
)]
async fn the_test_is_added_at_the_old_address(
    world: &mut WebWorld,
    first: String,
    second: String,
    tournament: String,
) {
    let path = tests_at(world, &tournament, "/api/site");
    let body = body_of(world, &first, &second, &tournament);
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "a test between no teams is added to {string}")]
async fn a_test_between_no_teams_is_added(world: &mut WebWorld, tournament: String) {
    let path = tests_at(world, &tournament, "/api/v1");
    let body = body_of(world, "", "", &tournament);
    told(world, Method::POST, &path, Some(body)).await;
}

// What the website's own page lists, which is how a manager sees them: a test is a competition of
// the tournament.
#[when(expr = "the competitions of {string} are listed to the caller")]
async fn the_competitions_are_listed(world: &mut WebWorld, tournament: String) {
    let path = format!(
        "/api/site/tournaments/{}/competitions",
        bare(world, &tournament)
    );
    listed_to_the_caller(world, &path, "The site would not list them.").await;
}

#[then("the API says the id of the test")]
async fn the_api_says_the_id_of_the_test(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("competition/"), "{id}");
}

#[then("the site lists one competition")]
async fn the_site_lists_one_competition(world: &mut WebWorld) {
    let competitions = answered(world)
        .field("competitions")
        .and_then(Value::as_array)
        .expect("The site listed no competitions.");
    assert_eq!(competitions.len(), 1);
}
