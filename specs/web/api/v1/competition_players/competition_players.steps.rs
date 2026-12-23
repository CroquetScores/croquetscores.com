//! Players entered in a competition through the API (`competition_players.feature`), asked as the
//! website's page or an app asks: a plain request, signed in by a session, a key or neither, as the
//! scenario chose.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_competition_games_competition_games::{
    competition_at, competition_listed_to_the_caller,
};
use crate::support::browsing::ids::part_of;
use crate::support::world::WebWorld;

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

// Every bye is the tournament player whose every digit is 0.
const BYE: &str = "00000000-0000-0000-0000-000000000000";

async fn a_bye_put_into(world: &mut WebWorld, place: Value, competition: &str, tournament: &str) {
    let path = format!(
        "{}/players",
        competition_at(world, competition, tournament, "/api/v1")
    );
    let body = json!({ "player": BYE, "place": place });
    told(world, Method::POST, &path, Some(body)).await;
}

#[given(
    regex = r#"^a bye is put into the (first|second|third|fourth|fifth) place of "([^"]*)" of "([^"]*)"$"#
)]
#[when(
    regex = r#"^a bye is put into the (first|second|third|fourth|fifth) place of "([^"]*)" of "([^"]*)"$"#
)]
async fn a_bye_is_put_into_the_place(
    world: &mut WebWorld,
    ordinal: String,
    competition: String,
    tournament: String,
) {
    let place = match ordinal.as_str() {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "fifth" => 5,
        _ => unreachable!("the step's pattern allows no other"),
    };
    a_bye_put_into(world, json!(place), &competition, &tournament).await;
}

// The place as it was typed: a number where it reads as one, so that a fraction or a 0 is sent as
// a number an app might send, and text where it does not.
#[when(expr = "a bye is put into the place {string} of {string} of {string}")]
async fn a_bye_is_put_into_the_place_written(
    world: &mut WebWorld,
    place: String,
    competition: String,
    tournament: String,
) {
    let sent = serde_json::from_str::<Value>(&place)
        .ok()
        .filter(Value::is_number)
        .unwrap_or(Value::String(place));
    a_bye_put_into(world, sent, &competition, &tournament).await;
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
    competition_listed_to_the_caller(world, &competition, &tournament, "players").await;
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
