//! The public API's list of an association croquet world ranking player's games
//! (`world_ranking_player_games.feature`), asked as an app asks: plain requests, with the key as a
//! bearer token when it has one. What the answers about a page, a mark and a date say is read by
//! the steps the tournaments' list already has (`tournaments.steps.rs`), and "no games are listed"
//! is the competition's (`competition.steps.rs`), which reads the same field of an answer. The
//! TypeScript is
//! `specs/web/api/v1/ac/world-ranking-player-games/worldRankingPlayerGames.steps.ts`.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_v1_ac_world_ranking_players_world_ranking_players::id_of;
use crate::api_v1_api_of_apps::{Headers, answered, asked, bearer, key_made, scene_of};
use crate::support::world::WebWorld;

fn bare(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

fn games_path(id: &str, more: &[(&str, &str)]) -> String {
    let asks = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(more)
        .finish();
    let path = format!("/api/v1/ac/world-ranking-players/{}/games", bare(id));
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

#[given(expr = "the games of the world ranking player {string} are asked with that key")]
#[when(expr = "the games of the world ranking player {string} are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld, player: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[], &headers).await;
}

#[when(expr = "the games of the world ranking player {string} are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld, player: String) {
    asked_of(world, &player, &[], &Vec::new()).await;
}

#[when(expr = "the games of the world ranking player {string} are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, player: String, key: String) {
    asked_of(world, &player, &[], &bearer(&key)).await;
}

#[when(expr = "the games of the world ranking player with the id {string} are asked with that key")]
async fn asked_by_id_with_that_key(world: &mut WebWorld, id: String) {
    let headers = with_that_key(world);
    asked(world, &games_path(&id, &[]), &headers).await;
}

#[when(
    expr = "the games of the world ranking player {string} are asked with that key and a page size of {int}"
)]
async fn asked_with_a_page_size(world: &mut WebWorld, player: String, size: i64) {
    let headers = with_that_key(world);
    let size = size.to_string();
    asked_of(world, &player, &[("pageSize", &size)], &headers).await;
}

#[when(
    expr = "the games of the world ranking player {string} are asked with that key and a page size of {string}"
)]
async fn asked_with_a_page_size_said(world: &mut WebWorld, player: String, size: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("pageSize", &size)], &headers).await;
}

#[when(
    expr = "the games of the world ranking player {string} are asked for page {int} with that key and a page size of {int}"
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
    expr = "the games of the world ranking player {string} are asked for page {string} with that key"
)]
async fn asked_for_a_page_said(world: &mut WebWorld, player: String, page: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("page", &page)], &headers).await;
}

#[when(
    expr = "the games of the world ranking player {string} are asked with that key changed since {string}"
)]
async fn asked_changed_since(world: &mut WebWorld, player: String, moment: String) {
    let headers = with_that_key(world);
    asked_of(world, &player, &[("changedSince", &moment)], &headers).await;
}

// With the mark of the first full answer, since a 304 repeats none, so a scenario that asks again
// more than once asks about the same thing.
#[when(
    expr = "the games of the world ranking player {string} are asked again with that key and the mark it gave"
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

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("games")
        .and_then(Value::as_array)
        .expect("The API listed no games.")
}

const PLACES: [&str; 3] = ["first", "second", "third"];

fn game_at<'a>(world: &'a WebWorld, place: &str) -> &'a Value {
    let at = PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows");
    listed(world)
        .get(at)
        .unwrap_or_else(|| panic!("No {place} game was listed."))
}

// The one game a scenario that says "the game" is about.
fn only_game(world: &WebWorld) -> &Value {
    assert_eq!(listed(world).len(), 1, "Not exactly one game was listed.");
    game_at(world, "first")
}

/// What the field `field` of the one game listed says, where it says anything.
fn only_game_says<'a>(world: &'a WebWorld, field: &str) -> Option<&'a Value> {
    only_game(world).get(field)
}

#[then("one game is listed")]
async fn one_game_is_listed(world: &mut WebWorld) {
    assert_eq!(listed(world).len(), 1);
}

#[then(expr = "the API says there is {int} game in all")]
async fn there_is_game_in_all(world: &mut WebWorld, total: i64) {
    assert_eq!(answered(world).field("total"), Some(&json!(total)));
}

#[then(expr = "the page lists {int} games")]
async fn the_page_lists_games(world: &mut WebWorld, count: usize) {
    assert_eq!(listed(world).len(), count);
}

#[then(expr = "the API says there are {int} games in all")]
async fn there_are_games_in_all(world: &mut WebWorld, total: i64) {
    assert_eq!(answered(world).field("total"), Some(&json!(total)));
}

#[then("the game says its id")]
async fn the_game_says_its_id(world: &mut WebWorld) {
    let id = only_game_says(world, "id").and_then(Value::as_str);
    assert!(
        id.is_some_and(|id| world.games.values().any(|each| each == id)),
        "The game's id was not one a game was added with."
    );
}

/// The id of the competition the scenario calls `name`, in whichever tournament it is.
///
/// # Panics
///
/// Where not exactly one competition is called that.
fn competition_called(world: &WebWorld, name: &str) -> String {
    let found: Vec<&String> = world
        .competitions
        .iter()
        .filter(|(key, _)| key.split('\u{0}').nth(1) == Some(name))
        .map(|(_, id)| id)
        .collect();
    assert_eq!(found.len(), 1, "No competition called {name}.");
    found[0].clone()
}

#[then(expr = "the game says the id of {string}")]
async fn the_game_says_the_id_of(world: &mut WebWorld, name: String) {
    if let Some(tournament) = world.tournaments.get(&name) {
        assert_eq!(
            only_game_says(world, "tournamentId"),
            Some(&Value::String(tournament.id.clone()))
        );
        return;
    }
    let id = competition_called(world, &name);
    assert_eq!(
        only_game_says(world, "competitionId"),
        Some(&Value::String(id))
    );
}

#[then("the game says the player won")]
async fn the_game_says_the_player_won(world: &mut WebWorld) {
    assert_eq!(only_game_says(world, "won"), Some(&Value::Bool(true)));
}

#[then("the game says the player did not win")]
async fn the_game_says_the_player_did_not_win(world: &mut WebWorld) {
    assert_eq!(only_game_says(world, "won"), Some(&Value::Bool(false)));
}

#[then("the first game says the player won")]
async fn the_first_game_says_the_player_won(world: &mut WebWorld) {
    assert_eq!(game_at(world, "first").get("won"), Some(&Value::Bool(true)));
}

#[then("the second game says the player did not win")]
async fn the_second_game_says_the_player_did_not_win(world: &mut WebWorld) {
    assert_eq!(
        game_at(world, "second").get("won"),
        Some(&Value::Bool(false))
    );
}

#[then(expr = "the game says the player scored {string}")]
async fn the_game_says_the_player_scored(world: &mut WebWorld, score: String) {
    assert_eq!(only_game_says(world, "score"), Some(&Value::String(score)));
}

#[then(expr = "the game says the opponent scored {string}")]
async fn the_game_says_the_opponent_scored(world: &mut WebWorld, score: String) {
    assert_eq!(
        only_game_says(world, "opponentScore"),
        Some(&Value::String(score))
    );
}

#[then(expr = "the game says the id of the world ranking player {string} as the opponent")]
async fn the_game_says_the_opponents_id(world: &mut WebWorld, name: String) {
    assert_eq!(
        only_game_says(world, "opponentId"),
        Some(&Value::String(id_of(world, &name)))
    );
}

#[then("the game says the opponent is not a world ranking player")]
async fn the_opponent_is_not_a_world_ranking_player(world: &mut WebWorld) {
    assert_eq!(only_game_says(world, "opponentId"), Some(&Value::Null));
}

#[then(expr = "the game says the opponent is called {string}")]
async fn the_game_says_the_opponent_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(
        only_game_says(world, "opponentName"),
        Some(&Value::String(name))
    );
}

// Each said as one step, by the field it reads and what that field holds.
#[then(
    regex = r"^the game says it (was not drawn|was drawn|was not archived|was archived|was not withdrawn|was withdrawn)$"
)]
async fn the_game_says_it(world: &mut WebWorld, said: String) {
    let (field, value) = match said.as_str() {
        "was not drawn" => ("drawn", false),
        "was drawn" => ("drawn", true),
        "was not archived" => ("archived", false),
        "was archived" => ("archived", true),
        "was not withdrawn" => ("withdrawn", false),
        "was withdrawn" => ("withdrawn", true),
        _ => unreachable!("the step's pattern allows no other"),
    };
    assert_eq!(only_game_says(world, field), Some(&Value::Bool(value)));
}

#[then(expr = "the game says it was added at {string}")]
async fn the_game_says_it_was_added_at(world: &mut WebWorld, moment: String) {
    assert_eq!(
        only_game_says(world, "addedAt"),
        Some(&Value::String(moment))
    );
}

#[then(expr = "the game says it last changed at {string}")]
async fn the_game_says_it_last_changed_at(world: &mut WebWorld, moment: String) {
    assert_eq!(
        only_game_says(world, "changedAt"),
        Some(&Value::String(moment))
    );
}

// Which competition a listed game is in, by the name the scenario gave it.
#[then(regex = r#"^the (first|second|third) game listed is in "([^"]*)"$"#)]
async fn the_game_listed_is_in(world: &mut WebWorld, place: String, name: String) {
    let id = competition_called(world, &name);
    assert_eq!(
        game_at(world, &place).get("competitionId"),
        Some(&Value::String(id))
    );
}

/// The mark of the first game, as the scenario kept it.
struct MarkKept(Option<Value>);

#[given("the mark of the first game is kept")]
async fn the_mark_of_the_first_game_is_kept(world: &mut WebWorld) {
    let mark = game_at(world, "first").get("etag").cloned();
    world.keep(MarkKept(mark));
}

#[then("the first game says the mark it said before")]
async fn the_first_game_says_the_mark_it_said_before(world: &mut WebWorld) {
    let before = world
        .kept::<MarkKept>()
        .and_then(|MarkKept(mark)| mark.clone());
    assert_eq!(game_at(world, "first").get("etag").cloned(), before);
}

#[then("the first game says another mark than it said before")]
async fn the_first_game_says_another_mark(world: &mut WebWorld) {
    let before = world
        .kept::<MarkKept>()
        .and_then(|MarkKept(mark)| mark.clone())
        .expect("No mark was kept.");
    assert_ne!(game_at(world, "first").get("etag"), Some(&before));
}
