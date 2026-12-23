//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: blocks and Swiss competitions.

use super::super::super::asking::http::client;
use super::super::super::browsing::ids::part_of;
use super::super::super::running::control::session_for;
use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::{Value, json};

use super::{made_id, object, spread, tournament_of, within};

#[given(expr = "{string} has added the block {string} to {string}")]
async fn has_added_the_block_to(
    world: &mut WebWorld,
    manager: String,
    block: String,
    tournament: String,
) {
    let body = spread(
        object(json!({
            "manager": manager,
            "tournament": tournament_of(world, &tournament).id,
            "name": block,
        })),
        &world.of_the_next_block,
    );
    let id = made_id("add the block", "/tournaments/blocks", body).await;
    world.competitions.insert(within(&tournament, &block), id);
}

#[given(expr = "the block is to be the best of {int}")]
async fn the_block_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world
        .of_the_next_block
        .insert("bestOf".to_owned(), json!(best_of));
}

#[given(expr = "the block is to go by the tie break {string}")]
async fn the_block_is_to_go_by_the_tie_break(world: &mut WebWorld, tie_break: String) {
    world
        .of_the_next_block
        .insert("tieBreak".to_owned(), json!(tie_break));
}

#[given(expr = "{string} has added the Swiss {string} to {string}")]
async fn has_added_the_swiss_to(
    world: &mut WebWorld,
    manager: String,
    swiss: String,
    tournament: String,
) {
    let mut body = object(json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "name": swiss,
    }));
    if let Some(rules) = world.of_the_next_block.get("rules") {
        body.insert("rules".to_owned(), rules.clone());
    }
    let id = made_id("add the Swiss", "/tournaments/swisses", Value::Object(body)).await;
    world.competitions.insert(within(&tournament, &swiss), id);
}

#[given(expr = "the block is to be played in {int} round(s)")]
async fn the_block_is_to_be_played_in_rounds(world: &mut WebWorld, rounds: i64) {
    world
        .of_the_next_block
        .insert("rounds".to_owned(), json!(rounds));
}

// The block changed as its manager changes one, signed in and from the competition dialog: what it
// is the best of and its tie break as the block was given them, with the rounds asked for. The
// test control has no way of its own to change a block, and needs none while the dialog's does.
#[given(
    expr = "{string} has changed the block {string} of {string} to be played in {int} round(s)"
)]
async fn has_changed_the_block_to_be_played_in_rounds(
    world: &mut WebWorld,
    manager: String,
    block: String,
    tournament: String,
    rounds: i64,
) {
    let id = world
        .competitions
        .get(&within(&tournament, &block))
        .unwrap_or_else(|| panic!("There is no block {block} in {tournament}."))
        .clone();
    let mut body = object(json!({
        "kind": "block",
        "name": block,
        "bestOf": world.of_the_next_block.get("bestOf").cloned().unwrap_or(json!(1)),
        "rounds": rounds,
    }));
    if let Some(tie_break) = world.of_the_next_block.get("tieBreak") {
        body.insert("tieBreak".to_owned(), tie_break.clone());
    }
    let path = format!(
        "{}/api/v1/tournaments/{}/competitions/{}/change",
        world.base_url,
        part_of(&tournament_of(world, &tournament).id),
        part_of(&id),
    );
    let answer = client()
        .post(path)
        .header("cookie", format!("session={}", session_for(&manager).await))
        .header("sec-fetch-site", "same-origin")
        .header("content-type", "application/json")
        .body(Value::Object(body).to_string())
        .send()
        .await
        .expect("the change of the block");
    assert!(
        answer.status().is_success(),
        "{manager} could not change the block {block}: {}",
        answer.status()
    );
}
