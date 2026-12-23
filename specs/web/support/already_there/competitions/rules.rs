//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: how a competition is played and counted, and a
//! competition archived and restored.

use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::{Map, Value, json};

use super::{competition_id, made, object, tournament_of};

// What the scenario says of the next block's rules, said as the dialog says them.
fn rules_of(world: &mut WebWorld, said: &Map<String, Value>) {
    let mut rules = match world.of_the_next_block.get("rules") {
        Some(Value::Object(before)) => before.clone(),
        _ => Map::new(),
    };
    for (name, value) in said {
        rules.insert(name.clone(), value.clone());
    }
    world
        .of_the_next_block
        .insert("rules".to_owned(), Value::Object(rules));
}

#[given(expr = "the competition is said to have a maximum of {int} hoops")]
async fn the_competition_is_said_to_have_a_maximum_of_hoops(
    world: &mut WebWorld,
    maximum_hoops: i64,
) {
    rules_of(world, &object(json!({ "maximumHoops": maximum_hoops })));
}

#[given("the competition is said to have no maximum number of hoops")]
async fn the_competition_is_said_to_have_no_maximum_number_of_hoops(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "maximumHoops": null })));
}

#[given("the competition is to allow drawn results")]
async fn the_competition_is_to_allow_drawn_results(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "drawsAllowed": true })));
}

#[given("the competition is to be played as Advantage")]
async fn the_competition_is_to_be_played_as_advantage(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "advantage": true })));
}

#[given(expr = "{string} has archived the competition {string} in {string}")]
async fn has_archived_the_competition_in(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
    });
    made(
        "archive the competition",
        "/tournaments/competitions/archive",
        body,
    )
    .await;
}

#[given(expr = "{string} has restored the competition {string} in {string}")]
async fn has_restored_the_competition_in(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
    });
    made(
        "restore the competition",
        "/tournaments/competitions/restore",
        body,
    )
    .await;
}

#[given("nothing is said of how the competition is played and counted")]
async fn nothing_is_said_of_how_the_competition_is_played_and_counted(world: &mut WebWorld) {
    world.of_the_next_block.remove("rules");
}

#[given("the competition is to be played under handicap")]
async fn the_competition_is_to_be_played_under_handicap(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "handicap": true })));
}

#[given(regex = r"^the competition is said (not )?to count towards the world rankings$")]
async fn the_competition_is_said_to_count_towards_the_world_rankings(
    world: &mut WebWorld,
    not: String,
) {
    rules_of(world, &object(json!({ "worldRankings": not.is_empty() })));
}
