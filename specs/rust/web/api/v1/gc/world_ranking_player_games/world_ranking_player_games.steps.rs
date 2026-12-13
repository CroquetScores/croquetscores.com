//! The public API's list of a golf croquet world ranking player's games
//! (`world_ranking_player_games.feature`), asked as an app asks: plain requests, with the key as a
//! bearer token when it has one. What an answer says of a game, a page, a mark and a date is read
//! by the steps the association croquet list of games already has (`ac/world_ranking_player_games`),
//! which read the same fields of an answer, so only what asks for golf croquet's games and what
//! names a golf croquet player is written here. The TypeScript is
//! `specs/web/api/v1/gc/world-ranking-player-games/worldRankingPlayerGames.steps.ts`.
use cucumber::{given, then, when};
use serde_json::Value;

use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::api_v1_gc_world_ranking_players_world_ranking_players::id_of;
use crate::support::world::WebWorld;

fn bare(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

fn games_path(id: &str, more: &[(&str, &str)]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(more)
        .finish();
    let path = format!("/api/v1/gc/world-ranking-players/{}/games", bare(id));
    if asks.is_empty() {
        path
    } else {
        format!("{path}?{asks}")
    }
}

fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

async fn asked_of(world: &mut WebWorld, player: &str, more: &[(&str, &str)], headers: &Headers) {
    scene_of(world).earlier = None;
    let path = games_path(&id_of(world, player), more);
    asked(world, &path, headers).await;
}

#[given(
    expr = "the games of the golf croquet world ranking player {string} are asked with that key"
)]
#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked with that key"
)]
async fn asked_with_that_key(world: &mut WebWorld, player: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[], &headers).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} from {string} are asked with that key"
)]
async fn asked_of_one_from_a_country(world: &mut WebWorld, player: String, country: String) {
    let headers = with_that_key(world);
    asked_of(world, &format!("{player} from {country}"), &[], &headers).await;
}

#[when(expr = "the games of the golf croquet world ranking player {string} are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld, player: String) {
    asked_of(world, &player, &[], &Vec::new()).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked with the key {string}"
)]
async fn asked_with_the_key(world: &mut WebWorld, player: String, key: String) {
    asked_of(world, &player, &[], &bearer(&key)).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player with the id {string} are asked with that key"
)]
async fn asked_by_id_with_that_key(world: &mut WebWorld, id: String) {
    let headers = with_that_key(world);
    asked(world, &games_path(&id, &[]), &headers).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked with that key and a page size of {int}"
)]
async fn asked_with_a_page_size(world: &mut WebWorld, player: String, size: i64) {
    let headers = with_that_key(world);
    let size = size.to_string();
    asked_of(world, &player, &[("pageSize", &size)], &headers).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked with that key and a page size of {string}"
)]
async fn asked_with_a_page_size_said(world: &mut WebWorld, player: String, size: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("pageSize", &size)], &headers).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked for page {int} with that key and a page size of {int}"
)]
async fn asked_for_a_page_with_a_page_size(
    world: &mut WebWorld,
    player: String,
    page: i64,
    size: i64,
) {
    let headers = with_that_key(world);
    let (page, size) = (page.to_string(), size.to_string());
    asked_of(
        world,
        &player,
        &[("page", &page), ("pageSize", &size)],
        &headers,
    )
    .await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked for page {string} with that key"
)]
async fn asked_for_a_page_said(world: &mut WebWorld, player: String, page: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("page", &page)], &headers).await;
}

#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked with that key changed since {string}"
)]
async fn asked_changed_since(world: &mut WebWorld, player: String, moment: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("changedSince", &moment)], &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none, so a scenario that asks again
// more than once asks about the same thing.
#[when(
    expr = "the games of the golf croquet world ranking player {string} are asked again with that key and the mark it gave"
)]
async fn asked_again_with_the_mark(world: &mut WebWorld, player: String) {
    let earlier = match scene_of(world).earlier.clone() {
        Some(earlier) => earlier,
        None => answered(world).clone(),
    };
    let mark = earlier
        .header("etag")
        .expect("The API gave no mark.")
        .to_owned();
    scene_of(world).earlier = Some(earlier);
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    let path = games_path(&id_of(world, &player), &[]);
    asked(world, &path, &headers).await;
}

#[then(
    expr = "the game says the id of the golf croquet world ranking player {string} as the opponent"
)]
async fn the_game_says_the_opponents_id(world: &mut WebWorld, name: String) {
    let games = answered(world)
        .field("games")
        .and_then(Value::as_array)
        .expect("The API listed no games.");
    assert_eq!(games.len(), 1, "Not exactly one game was listed.");
    assert_eq!(
        games[0].get("opponentId"),
        Some(&Value::String(id_of(world, &name) + "x"))
    );
}
