//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: blocks and Swiss competitions.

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

#[given(expr = "the block is to be played in {int} rounds")]
async fn the_block_is_to_be_played_in_rounds(world: &mut WebWorld, rounds: i64) {
    world
        .of_the_next_block
        .insert("rounds".to_owned(), json!(rounds));
}
