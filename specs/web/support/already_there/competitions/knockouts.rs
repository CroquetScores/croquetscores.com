//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: knockouts and their rounds.

use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::{Map, Value, json};

use super::{BYE, ROUNDS_AT, competition_id, made, made_id, object, tournament_of, within};

// Said as JavaScript sets an array's member past its end: what lies between is left empty, which
// is written as null.
fn say_round(world: &mut WebWorld, which: &str, games: i64) {
    let mut said = match world.of_the_next_knockout.get("rounds") {
        Some(Value::Array(rounds)) => rounds.clone(),
        _ => Vec::new(),
    };
    let at = ROUNDS_AT
        .iter()
        .position(|each| *each == which)
        .unwrap_or_else(|| panic!("There is no {which} round."));
    if said.len() <= at {
        said.resize(at + 1, Value::Null);
    }
    said[at] = json!(games);
    world
        .of_the_next_knockout
        .insert("rounds".to_owned(), Value::Array(said));
}

#[given(expr = "the knockout is to have a draw of {int} places")]
async fn the_knockout_is_to_have_a_draw_of_places(world: &mut WebWorld, places: i64) {
    world
        .of_the_next_knockout
        .insert("places".to_owned(), json!(places));
}

#[given(
    regex = r"^(?:the knockout's|its) (first|second|third|fourth) round is to be the best of (\d+)$"
)]
async fn the_knockouts_round_is_to_be_the_best_of(world: &mut WebWorld, which: String, games: i64) {
    say_round(world, &which, games);
}

#[given(expr = "{string} has added the knockout {string} to {string}")]
async fn has_added_the_knockout_to(
    world: &mut WebWorld,
    manager: String,
    knockout: String,
    tournament: String,
) {
    let places = world
        .of_the_next_knockout
        .get("places")
        .and_then(Value::as_i64)
        .unwrap_or(4);
    let said = match world.of_the_next_knockout.get("rounds") {
        Some(Value::Array(rounds)) => rounds.clone(),
        _ => Vec::new(),
    };
    // As many rounds as halvings of the draw, as `Array.from` makes as many as the whole of its
    // logarithm.
    let count = u64::try_from(places)
        .ok()
        .filter(|places| *places > 0)
        .map_or(0, u64::ilog2);
    let rounds: Vec<Value> = (0..count as usize)
        .map(|at| match said.get(at) {
            Some(games) if !games.is_null() => games.clone(),
            _ => json!(1),
        })
        .collect();
    let mut body = object(json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "name": knockout,
        "places": places,
        "rounds": rounds,
    }));
    if let Some(rules) = world.of_the_next_block.get("rules") {
        body.insert("rules".to_owned(), rules.clone());
    }
    let id = made_id(
        "add the knockout",
        "/tournaments/knockouts",
        Value::Object(body),
    )
    .await;
    world.of_the_next_knockout = Map::new();
    world
        .competitions
        .insert(within(&tournament, &knockout), id);
}

#[given(expr = "{string} has entered a bye in {string} of {string}")]
async fn has_entered_a_bye_in_of(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": BYE,
    });
    made("enter the bye", "/competitions/players", body).await;
}
