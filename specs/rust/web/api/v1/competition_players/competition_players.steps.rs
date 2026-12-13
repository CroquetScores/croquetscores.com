//! Players entered in a competition through the API (`competition_players.feature`), asked as the
//! website's page or an app asks: a plain request, signed in by a session, a key or neither, as the
//! scenario chose. The TypeScript is
//! `specs/web/api/v1/competition-players/competitionPlayers.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{Answer, answered, said_as_text, scene_of, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::http::client;
use crate::support::world::WebWorld;

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

// The tournament and the competition, each by the part of its id after its kind.
fn competition_at(world: &WebWorld, competition: &str, tournament: &str, api: &str) -> String {
    let id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."));
    format!(
        "{api}/tournaments/{}/competitions/{}",
        bare(world, tournament),
        part_of(id)
    )
}

fn player_of(world: &WebWorld, player: &str, tournament: &str) -> String {
    let id = world
        .players
        .get(&within(tournament, player))
        .unwrap_or_else(|| panic!("No player called {player} in {tournament}."));
    part_of(id).to_owned()
}

#[given(expr = "the player {string} is put into {string} of {string}")]
#[when(expr = "the player {string} is put into {string} of {string}")]
async fn the_player_is_put_into(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/players",
        competition_at(world, &competition, &tournament, "/api/v1")
    );
    let body = json!({ "player": player_of(world, &player, &tournament) });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "the player {string} is put into {string} of {string} at the address it was at")]
async fn the_player_is_put_into_at_the_address_it_was_at(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/players",
        competition_at(world, &competition, &tournament, "/api/site")
    );
    let body = json!({ "player": player_of(world, &player, &tournament) });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(
    expr = "the players {string} and {string} are put into {string} of {string} through the API"
)]
async fn the_players_are_put_into_through_the_api(
    world: &mut WebWorld,
    first: String,
    second: String,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/players/many",
        competition_at(world, &competition, &tournament, "/api/v1")
    );
    let players: Vec<String> = [first, second]
        .iter()
        .map(|name| player_of(world, name, &tournament))
        .collect();
    let body = json!({ "players": players });
    told(world, Method::POST, &path, Some(body)).await;
}

// What the website's own page lists, which is how a manager sees who is in.
#[when(expr = "the players of {string} in {string} are listed to the caller")]
async fn the_players_are_listed_to_the_caller(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let session = scene_of(world)
        .session
        .clone()
        .expect("The caller is not signed in.");
    let path = format!(
        "{}/players",
        competition_at(world, &competition, &tournament, "/api/site")
    );
    let answer = client()
        .get(format!("{}{path}", world.base_url))
        .header("cookie", format!("session={session}"))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = answer.status().as_u16();
    assert_eq!(status, 200, "The site would not list the players.");
    let headers = answer.headers().clone();
    let text = answer.text().await.unwrap_or_default();
    let body: Value = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("{text} is not the players listed, as JSON ({failure})"));
    scene_of(world).answer = Some(Answer {
        status,
        headers,
        body,
    });
}

#[then("the API says the id of the player in the competition")]
async fn the_api_says_the_id_of_the_player_in_the_competition(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("competition-player/"), "{id}");
}

#[then(expr = "the first player the site lists is {string}")]
async fn the_first_player_the_site_lists_is(world: &mut WebWorld, name: String) {
    let first = answered(world)
        .field("players")
        .and_then(Value::as_array)
        .and_then(|players| players.first())
        .and_then(|player| player.get("name"));
    assert_eq!(first, Some(&Value::String(name)));
}
