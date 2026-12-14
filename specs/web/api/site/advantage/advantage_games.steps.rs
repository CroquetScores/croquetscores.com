//! The games of an Advantage competition, as the admin sends and reads them
//! (`advantage_games.feature`): hoops and targets in place of scores. The TypeScript was
//! `specs/web/api/site/advantage/advantageGames.steps.ts`.
use std::collections::HashMap;

use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::{
    MANAGER, answered_of, asked, bare, made, scene_read, tournament_id_of, within,
};
use crate::support::kept::games_of;
use crate::support::world::WebWorld;

/// The players and games these steps made, by the block and their names, kept here rather than on
/// the scene the other steps share.
#[derive(Debug, Default)]
struct Made {
    /// The players of the tournament, by name, by their ids in it.
    players: HashMap<String, String>,
    /// A player entered in a block, by block and name, by their id in it.
    entered: HashMap<String, String>,
    /// A game, by block, winner and loser, by its id.
    games: HashMap<String, String>,
}

fn block_of(world: &WebWorld, name: &str) -> String {
    let scene = scene_read(world);
    scene
        .competitions
        .get(&within(&scene.usual, name))
        .unwrap_or_else(|| panic!("The tournament has no block {name}."))
        .clone()
}

fn entered_in(world: &WebWorld, block: &str, player: &str) -> String {
    world
        .kept::<Made>()
        .and_then(|made| made.entered.get(&within(block, player)))
        .unwrap_or_else(|| panic!("{player} was not entered in {block}."))
        .clone()
}

#[given(expr = "the players {string} and {string} have been entered in {string}")]
async fn the_players_have_been_entered_in(
    world: &mut WebWorld,
    first: String,
    second: String,
    block: String,
) {
    let usual = scene_read(world).usual.clone();
    let tournament = tournament_id_of(world, &usual);
    let competition = block_of(world, &block);
    for name in [&first, &second] {
        // A player is added to the tournament once and entered in each block.
        let known = world.kept_mut::<Made>().players.get(name).cloned();
        let id = if let Some(id) = known {
            id
        } else {
            let id = made(
                "add the player",
                "/tournaments/players",
                json!({ "manager": MANAGER, "tournament": tournament, "player": { "name": name } }),
            )
            .await;
            world
                .kept_mut::<Made>()
                .players
                .insert(name.clone(), id.clone());
            id
        };
        let entered = made(
            "enter the player",
            "/competitions/players",
            json!({
                "manager": MANAGER,
                "tournament": tournament,
                "competition": competition,
                "player": id,
            }),
        )
        .await;
        world
            .kept_mut::<Made>()
            .entered
            .insert(within(&block, name), entered);
    }
}

// A side is said as the hoops it made "of" its target, a number said as it was typed so that one
// that is not whole reaches the scoring fraction to be refused there. Written out whole in each
// step, since a step's pattern is read by cucumber as it is written and not made by a macro: a side
// is `(\S+) of (\S+)`, two are `<side> to <side>`, and a game is `"([^"]*)" beating "([^"]*)"`.

/// The four parts of a score as they were typed, with a "w" where the side is declared the winner.
fn hoops_and_targets(
    winner_hoops: &str,
    winner_target: &str,
    loser_hoops: &str,
    loser_target: &str,
) -> Map<String, Value> {
    let mut said = Map::new();
    said.insert("winnerHoops".to_owned(), json!(winner_hoops));
    said.insert("winnerTarget".to_owned(), json!(winner_target));
    said.insert("loserHoops".to_owned(), json!(loser_hoops));
    said.insert("loserTarget".to_owned(), json!(loser_target));
    said
}

#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) has been added to "([^"]*)"$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a step takes each thing its words say, as cucumber passes them"
)]
async fn the_game_has_been_added_to(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    block: String,
) {
    let usual = scene_read(world).usual.clone();
    let mut body = Map::new();
    body.insert("manager".to_owned(), json!(MANAGER));
    body.insert(
        "tournament".to_owned(),
        json!(tournament_id_of(world, &usual)),
    );
    body.insert("competition".to_owned(), json!(block_of(world, &block)));
    body.insert(
        "winner".to_owned(),
        json!(entered_in(world, &block, &winner)),
    );
    body.insert("loser".to_owned(), json!(entered_in(world, &block, &loser)));
    body.extend(hoops_and_targets(
        &winner_hoops,
        &winner_target,
        &loser_hoops,
        &loser_target,
    ));
    let id = made("add the game", "/competitions/games", Value::Object(body)).await;
    world
        .kept_mut::<Made>()
        .games
        .insert(within(&block, &format!("{winner}>{loser}")), id);
}

fn games_at(world: &WebWorld, block: &str) -> String {
    let scene = scene_read(world);
    format!(
        "/tournaments/{}/competitions/{}/games",
        scene.tournament(&scene.usual),
        bare(&block_of(world, block), "competition")
    )
}

// Adding and correcting a game have moved to /api/v1, while listing the games is still at
// /api/site, so the two are asked at different addresses.
fn games_written_at(world: &WebWorld, block: &str) -> String {
    format!("/api/v1{}", games_at(world, block))
}

// A game's players are named in the request by the part of their id in the competition after its
// kind (`gamePlayerOf`).
fn players_of(world: &WebWorld, block: &str, winner: &str, loser: &str) -> Map<String, Value> {
    let mut players = Map::new();
    players.insert(
        "winner".to_owned(),
        json!(bare(
            &entered_in(world, block, winner),
            "competition-player"
        )),
    );
    players.insert(
        "loser".to_owned(),
        json!(bare(&entered_in(world, block, loser), "competition-player")),
    );
    players
}

#[when(
    regex = r#"^a request as "([^"]*)" adds the game of "([^"]*)" beating "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) in "([^"]*)"( without the winner's hoops)?$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a step takes each thing its words say, as cucumber passes them"
)]
async fn a_request_adds_the_game_of(
    world: &mut WebWorld,
    host: String,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    block: String,
    without: String,
) {
    let mut said = hoops_and_targets(&winner_hoops, &winner_target, &loser_hoops, &loser_target);
    // A part not sent is one the request leaves out.
    if !without.is_empty() {
        said.remove("winnerHoops");
    }
    let mut body = players_of(world, &block, &winner, &loser);
    body.extend(said);
    let path = games_written_at(world, &block);
    asked(world, &host, Method::POST, &path, Some(Value::Object(body))).await;
}

// A score typed as points, which a competition that is not Advantage takes.
#[when(
    regex = r#"^a request as "([^"]*)" adds the game of "([^"]*)" beating "([^"]*)" typing (\S+) to (\S+) in "([^"]*)"$"#
)]
async fn a_request_adds_the_game_typing(
    world: &mut WebWorld,
    host: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    block: String,
) {
    let mut body = players_of(world, &block, &winner, &loser);
    body.insert("winnerScore".to_owned(), json!(winner_score));
    body.insert("loserScore".to_owned(), json!(loser_score));
    let path = games_written_at(world, &block);
    asked(world, &host, Method::POST, &path, Some(Value::Object(body))).await;
}

#[when(
    regex = r#"^a request as "([^"]*)" corrects the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" to (\S+) of (\S+) to (\S+) of (\S+)$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a step takes each thing its words say, as cucumber passes them"
)]
async fn a_request_corrects_the_game_of(
    world: &mut WebWorld,
    host: String,
    winner: String,
    loser: String,
    block: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
) {
    let game = world
        .kept::<Made>()
        .and_then(|made| {
            made.games
                .get(&within(&block, &format!("{winner}>{loser}")))
        })
        .unwrap_or_else(|| panic!("No game of {winner} beating {loser}."))
        .clone();
    let path = format!(
        "{}/{}/correct",
        games_written_at(world, &block),
        bare(&game, "game")
    );
    let body = hoops_and_targets(&winner_hoops, &winner_target, &loser_hoops, &loser_target);
    asked(world, &host, Method::POST, &path, Some(Value::Object(body))).await;
}

#[when(regex = r#"^a request as "([^"]*)" lists the games of "([^"]*)"$"#)]
async fn a_request_lists_the_games_of(world: &mut WebWorld, host: String, block: String) {
    let path = games_at(world, &block);
    asked(world, &host, Method::GET, &path, None).await;
}

// What the competition holds, as the site says it and not as an answer did, since a refused
// request is meant to have kept nothing.
#[then(
    regex = r#"^the competition "([^"]*)" holds the score of "([^"]*)" beating "([^"]*)" kept as "([^"]*)" to "([^"]*)"$"#
)]
async fn the_competition_holds_the_score_of(
    world: &mut WebWorld,
    block: String,
    winner: String,
    loser: String,
    winner_written: String,
    loser_written: String,
) {
    let games = games_of(&block_of(world, &block)).await;
    let winner_id = entered_in(world, &block, &winner);
    let loser_id = entered_in(world, &block, &loser);
    assert!(
        games.iter().any(|game| game.winner == winner_id
            && game.loser == loser_id
            && game.winner_written == winner_written
            && game.loser_written == loser_written),
        "{block} holds {:?}.",
        games
            .iter()
            .map(|game| format!("{} to {}", game.winner_written, game.loser_written))
            .collect::<Vec<_>>()
    );
}

#[then(regex = r#"^the competition "([^"]*)" holds no scores$"#)]
async fn the_competition_holds_no_scores(world: &mut WebWorld, block: String) {
    let games = games_of(&block_of(world, &block)).await;
    assert!(games.is_empty(), "{block} holds {games:?}.");
}

fn first_listed(world: &WebWorld) -> Value {
    let answer = answered_of(world);
    assert_eq!(answer.status, 200, "{}", answer.shown());
    answer
        .field("games")
        .and_then(Value::as_array)
        .and_then(|games| games.first())
        .cloned()
        .expect("The list has no games.")
}

#[then(regex = r#"^the list says the first game is kept as "([^"]*)" to "([^"]*)"$"#)]
async fn the_list_says_the_first_game_is_kept_as(
    world: &mut WebWorld,
    winner_score: String,
    loser_score: String,
) {
    let first = first_listed(world);
    assert_eq!(first["winnerScore"], Value::String(winner_score), "{first}");
    assert_eq!(first["loserScore"], Value::String(loser_score), "{first}");
}

#[then("the list says the first game had its winner declared")]
async fn the_list_says_the_first_game_had_its_winner_declared(world: &mut WebWorld) {
    let first = first_listed(world);
    assert_eq!(first.get("winnerWon"), Some(&Value::Bool(true)), "{first}");
}

/// A number as the scenario typed it, read as JavaScript's `Number` reads it, and written as JSON
/// writes it: `null` where it is not a number.
fn typed_number(typed: &str) -> Value {
    typed.parse::<i64>().map_or_else(
        |_| {
            typed
                .parse::<f64>()
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map_or(Value::Null, Value::Number)
        },
        |whole| json!(whole),
    )
}

#[then(regex = r"^the list says the first game was entered as (\S+) of (\S+) to (\S+) of (\S+)$")]
async fn the_list_says_the_first_game_was_entered_as(
    world: &mut WebWorld,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
) {
    let first = first_listed(world);
    // A part the list leaves out is none, which no number typed is.
    let entered: Vec<Option<Value>> = ["winnerHoops", "winnerTarget", "loserHoops", "loserTarget"]
        .iter()
        .map(|field| first.get(*field).cloned())
        .collect();
    let typed: Vec<Option<Value>> = [winner_hoops, winner_target, loser_hoops, loser_target]
        .iter()
        .map(|each| Some(typed_number(each)))
        .collect();
    assert_eq!(entered, typed, "{first}");
}
