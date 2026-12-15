//! What a manager asks of the website's own interface for a tournament's players, and what they
//! change in them (`tournament_players.feature`).
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, bare, told};
use crate::support::ids::part_of;
use crate::support::world::WebWorld;
use crate::support::world_ranking_players::{TieToSet, world_ranking_player_id};

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn players_at(world: &WebWorld, tournament: &str) -> String {
    format!("/api/site/tournaments/{}/players", bare(world, tournament))
}

fn player_part(world: &WebWorld, tournament: &str, player: &str) -> String {
    let id = world
        .players
        .get(&within(tournament, player))
        .unwrap_or_else(|| panic!("No player called {player} in {tournament}."));
    part_of(id).to_owned()
}

// ---- The list

fn listed(world: &WebWorld, name: &str) -> Value {
    list_of(world, "players")
        .into_iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "the players of the tournament {string} are asked for")]
async fn the_players_of_the_tournament_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = players_at(world, &tournament);
    asked_as_caller(world, &path).await;
}

#[when("the players of a tournament that is not there are listed")]
async fn the_players_of_a_tournament_that_is_not_there_are_listed(world: &mut WebWorld) {
    asked_as_caller(world, &format!("/api/site/tournaments/{NOBODY}/players")).await;
}

#[then(expr = "the player {string} listed represents {string}")]
async fn the_player_listed_represents(world: &mut WebWorld, name: String, representing: String) {
    let player = listed(world, &name);
    assert_eq!(
        player.get("representing"),
        Some(&Value::String(representing)),
        "{player}"
    );
}

#[then(expr = "the player {string} listed is tied to the world ranking player {string}")]
async fn the_player_listed_is_tied_to(world: &mut WebWorld, name: String, tied_to: String) {
    let id = world_ranking_player_id(&tied_to, None).await;
    let player = listed(world, &name);
    assert_eq!(
        player.get("worldRankingPlayerId"),
        Some(&Value::String(id)),
        "{player}"
    );
}

#[then(expr = "the player {string} listed has the handicap {string}")]
async fn the_player_listed_has_the_handicap(world: &mut WebWorld, name: String, handicap: String) {
    let player = listed(world, &name);
    assert_eq!(
        player.get("handicap"),
        Some(&Value::String(handicap)),
        "{player}"
    );
}

#[then(regex = r#"^the player "([^"]*)" listed is (not )?archived$"#)]
async fn the_player_listed_is_archived(world: &mut WebWorld, name: String, not: String) {
    let player = listed(world, &name);
    assert_eq!(
        player.get("archived"),
        Some(&Value::Bool(not.is_empty())),
        "{player}"
    );
}

#[then(regex = r#"^the player "([^"]*)" listed has (not )?played$"#)]
async fn the_player_listed_has_played(world: &mut WebWorld, name: String, not: String) {
    let player = listed(world, &name);
    assert_eq!(
        player.get("hasPlayed"),
        Some(&Value::Bool(not.is_empty())),
        "{player}"
    );
}

#[then(expr = "the player {string} listed is in the competition {string}")]
async fn the_player_listed_is_in_the_competition(
    world: &mut WebWorld,
    name: String,
    competition: String,
) {
    let player = listed(world, &name);
    assert!(
        player["competitions"]
            .as_array()
            .is_some_and(|competitions| competitions.contains(&Value::String(competition))),
        "{player}"
    );
}

#[then(expr = "the player {string} listed is known to the world rankings as {string}")]
async fn the_player_listed_is_known_to_the_world_rankings_as(
    world: &mut WebWorld,
    name: String,
    known: String,
) {
    let player = listed(world, &name);
    assert_eq!(
        player.get("worldRankingName"),
        Some(&Value::String(known)),
        "{player}"
    );
}

// ---- Adding several

/// What is written to be added, as the dialog sends it, kept beside the world rather than on it,
/// which every scenario in `specs/web` shares.
#[derive(Debug, Default)]
struct Written {
    fields: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn values(written: &str) -> Vec<String> {
    written
        .split(',')
        .map(|each| each.trim().to_owned())
        .collect()
}

#[given(expr = "the players are written with the fields {string}")]
async fn the_players_are_written_with_the_fields(world: &mut WebWorld, fields: String) {
    world.kept_mut::<Written>().fields = values(&fields);
}

#[given("the players are written with no fields")]
async fn the_players_are_written_with_no_fields(world: &mut WebWorld) {
    world.kept_mut::<Written>().fields = Vec::new();
}

#[given(expr = "the player is written {string}")]
async fn the_player_is_written(world: &mut WebWorld, row: String) {
    world.kept_mut::<Written>().rows.push(values(&row));
}

#[given(expr = "{int} players are written")]
async fn players_are_written(world: &mut WebWorld, count: usize) {
    let written = world.kept_mut::<Written>();
    for each in 1..=count {
        written.rows.push(vec![format!("Player {each}")]);
    }
}

#[given(expr = "the written players are added to {string}")]
#[when(expr = "the written players are added to {string}")]
async fn the_written_players_are_added_to(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/many", players_at(world, &tournament));
    let written = world.kept_mut::<Written>();
    let body = json!({ "fields": written.fields, "rows": written.rows });
    told(world, Method::POST, &path, Some(body)).await;
}

#[then(expr = "the website says {int} players were added")]
async fn the_website_says_players_were_added(world: &mut WebWorld, count: usize) {
    let answer = answered(world);
    assert_eq!(answer.status, 201, "{}", answer.body);
    let ids = answer
        .field("ids")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("The website said no ids: {}", answer.body));
    assert_eq!(ids.len(), count, "{}", answer.body);
}

// ---- Pairs

#[given(expr = "the pair of {string} and {string} is made in {string}")]
#[when(expr = "the pair of {string} and {string} is made in {string}")]
async fn the_pair_of_is_made_in(
    world: &mut WebWorld,
    first: String,
    second: String,
    tournament: String,
) {
    let path = format!("/api/site/tournaments/{}/pairs", bare(world, &tournament));
    let body = json!({
        "first": player_part(world, &tournament, &first),
        "second": player_part(world, &tournament, &second),
    });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "the pair of {string} and a player who is not there is made in {string}")]
async fn the_pair_of_and_a_player_who_is_not_there_is_made_in(
    world: &mut WebWorld,
    first: String,
    tournament: String,
) {
    let path = format!("/api/site/tournaments/{}/pairs", bare(world, &tournament));
    let body = json!({ "first": player_part(world, &tournament, &first), "second": NOBODY });
    told(world, Method::POST, &path, Some(body)).await;
}

#[then(expr = "the website says the pair is called {string}")]
async fn the_website_says_the_pair_is_called(world: &mut WebWorld, name: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 201, "{}", answer.body);
    assert_eq!(
        answer.field("name"),
        Some(&Value::String(name)),
        "{}",
        answer.body
    );
}

// ---- Correcting a player

/// What the player is to be called, kept beside the world as what is written is.
struct CalledAs(String);

#[given(expr = "the player is to be called {string}")]
async fn the_player_is_to_be_called(world: &mut WebWorld, name: String) {
    world.keep(CalledAs(name));
}

async fn correct(world: &mut WebWorld, tournament: &str, part: &str, called: &str) {
    let path = format!("{}/{part}", players_at(world, tournament));
    let name = world
        .kept::<CalledAs>()
        .map_or_else(|| called.to_owned(), |CalledAs(name)| name.clone());
    let mut body = Map::new();
    body.insert("name".to_owned(), Value::String(name));
    // What the scenario said of the next player is said over the name, as a spread says it.
    body.extend(world.of_the_next_player.clone());
    told(world, Method::PUT, &path, Some(Value::Object(body))).await;
}

#[given(expr = "the player {string} of {string} is corrected")]
#[when(expr = "the player {string} of {string} is corrected")]
async fn the_player_of_is_corrected(world: &mut WebWorld, player: String, tournament: String) {
    let part = player_part(world, &tournament, &player);
    correct(world, &tournament, &part, &player).await;
}

#[when(expr = "a player who is not there is corrected in {string}")]
async fn a_player_who_is_not_there_is_corrected_in(world: &mut WebWorld, tournament: String) {
    correct(world, &tournament, NOBODY, "Nobody").await;
}

// ---- The world ranking name

/// The world ranking name to set, kept beside the world as what is written is.
struct RankingName(String);

#[given(expr = "the world ranking name to set is {string}")]
async fn the_world_ranking_name_to_set_is(world: &mut WebWorld, name: String) {
    world.keep(RankingName(name));
}

async fn change_ranking_name(world: &mut WebWorld, tournament: &str, part: &str) {
    let path = format!(
        "{}/{part}/world-ranking-name",
        players_at(world, tournament)
    );
    let name = world
        .kept::<RankingName>()
        .map_or_else(String::new, |RankingName(name)| name.clone());
    let mut said = json!({ "worldRankingName": name });
    if let Some(TieToSet(id)) = world.kept::<TieToSet>() {
        said["worldRankingPlayerId"] = json!(id);
    }
    told(world, Method::PUT, &path, Some(said)).await;
}

#[given(expr = "the world ranking name of {string} in {string} is changed")]
#[when(expr = "the world ranking name of {string} in {string} is changed")]
async fn the_world_ranking_name_of_in_is_changed(
    world: &mut WebWorld,
    player: String,
    tournament: String,
) {
    let part = player_part(world, &tournament, &player);
    change_ranking_name(world, &tournament, &part).await;
}

#[when(expr = "the world ranking name of a player who is not there in {string} is changed")]
async fn the_world_ranking_name_of_a_player_who_is_not_there_is_changed(
    world: &mut WebWorld,
    tournament: String,
) {
    change_ranking_name(world, &tournament, NOBODY).await;
}
