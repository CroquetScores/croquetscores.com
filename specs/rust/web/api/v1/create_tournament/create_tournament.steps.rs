//! A tournament created through the API (`create_tournament.feature`), asked as the website's page
//! or an app asks: a plain request, signed in by a session, a key or neither, as the scenario
//! chose. The TypeScript is `specs/web/api/v1/create-tournament/createTournament.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::support::world::{MadeTournament, WebWorld};

// What a tournament is when the scenario says nothing else, which is what the new tournament page
// sends for the sport and format offered first.
fn usual(name: &str) -> Map<String, Value> {
    let Value::Object(usual) = json!({
        "name": name,
        "starts": "2026-10-03T00:00:00Z",
        "finishes": "2026-10-05T00:00:00Z",
        "format": "Standard",
        "sport": "ac",
        "country": "au",
        "region": "vic",
    }) else {
        unreachable!("a tournament is written as an object")
    };
    usual
}

async fn create(world: &mut WebWorld, tournament: Map<String, Value>, at: &str) {
    let answer = told(
        world,
        Method::POST,
        at,
        Some(Value::Object(tournament.clone())),
    )
    .await;
    if answer.status == 201
        && let Some(Value::String(name)) = tournament.get("name")
    {
        // Known by the name it was given, as the tournaments a scenario says are already there
        // are, so that what asks about it can name it.
        world.tournaments.insert(
            name.clone(),
            MadeTournament {
                id: said_as_text(answer.field("id")),
                manager: String::new(),
                request: tournament.clone(),
                address: said_as_text(answer.field("address")),
            },
        );
    }
}

const TOURNAMENTS: &str = "/api/v1/tournaments";

#[given(expr = "the tournament {string} is created")]
#[when(expr = "the tournament {string} is created")]
async fn the_tournament_is_created(world: &mut WebWorld, name: String) {
    create(world, usual(&name), TOURNAMENTS).await;
}

#[when(expr = "the tournament {string} is created at the address it was at")]
async fn the_tournament_is_created_at_the_old_address(world: &mut WebWorld, name: String) {
    create(world, usual(&name), "/api/site/tournaments").await;
}

#[given("a tournament with no name is created")]
#[when("a tournament with no name is created")]
async fn a_tournament_with_no_name_is_created(world: &mut WebWorld) {
    create(world, usual(""), TOURNAMENTS).await;
}

#[when("a tournament that finishes before it starts is created")]
async fn a_tournament_that_finishes_before_it_starts_is_created(world: &mut WebWorld) {
    let mut tournament = usual("Spring Open");
    tournament.insert("starts".to_owned(), json!("2026-10-05T00:00:00Z"));
    tournament.insert("finishes".to_owned(), json!("2026-10-03T00:00:00Z"));
    create(world, tournament, TOURNAMENTS).await;
}

#[given(expr = "a tournament with no name has been created {int} times")]
async fn a_tournament_with_no_name_has_been_created(world: &mut WebWorld, times: u32) {
    for _ in 0..times {
        create(world, usual(""), TOURNAMENTS).await;
    }
}

#[when("a tournament with no name and no country is created")]
async fn a_tournament_with_no_name_and_no_country_is_created(world: &mut WebWorld) {
    let mut tournament = usual("");
    tournament.insert("country".to_owned(), json!(""));
    create(world, tournament, TOURNAMENTS).await;
}

#[then(expr = "the API lists the broken rule {string}")]
async fn the_api_lists_the_broken_rule(world: &mut WebWorld, code: String) {
    let broken = answered(world)
        .field("broken")
        .and_then(Value::as_array)
        .expect("The API listed no broken rules.");
    assert!(
        broken
            .iter()
            .any(|each| each.get("code") == Some(&json!(code))),
        "The API did not list {code}: {}",
        Value::Array(broken.clone())
    );
}

#[given(expr = "an address there is nothing at has been posted to {int} times")]
async fn an_address_there_is_nothing_at_has_been_posted_to(world: &mut WebWorld, times: u32) {
    for _ in 0..times {
        told(world, Method::POST, "/api/v1/nothing-is-here", None).await;
    }
}

#[when("an address there is nothing at is posted to")]
async fn an_address_there_is_nothing_at_is_posted_to(world: &mut WebWorld) {
    told(world, Method::POST, "/api/v1/nothing-is-here", None).await;
}

#[then("the API says where the tournament is")]
async fn the_api_says_where_the_tournament_is(world: &mut WebWorld) {
    let answer = answered(world);
    let id = said_as_text(answer.field("id"));
    let address = said_as_text(answer.field("address"));
    assert!(id.starts_with("tournamentx/"), "{id}");
    assert!(address.starts_with("2026/ac/"), "{address}");
}
