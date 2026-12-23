//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: the tournaments made, and their blocks.

use super::super::{
    BLOCKS, COMPETITIONS_MOVED, MANAGER, TOURNAMENTS, TestControlSite, a_tournament_of,
    answered_with, controlled, read_whole, the_tournament, told_id,
};
use axum::http::StatusCode;
use cucumber::{given, when};
use serde_json::{Value, json};

// Asserted, since what is added to the tournament after is added to this one.
/// Has the control make a golf croquet tournament called `name` with `manager` its manager, and
/// keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a golf croquet tournament called {string} through the control"
)]
async fn a_golf_croquet_tournament_is_made(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    tournament_of(world, &manager, a_tournament_of(&name, "gc", "Standard")).await;
}

/// Has the control make a tournament called `name`, played by teams, with `manager` its manager,
/// and keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a tournament called {string} played by teams through the control"
)]
async fn a_tournament_of_teams_is_made(world: &mut TestControlSite, manager: String, name: String) {
    tournament_of(world, &manager, a_tournament_of(&name, "ac", "Teams")).await;
}

/// A tournament made as `tournament` says, for `manager`, and held to have been made.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the tournament's
/// id and address in JSON.
async fn tournament_of(world: &mut TestControlSite, manager: &str, tournament: Value) {
    let body = json!({ "manager": manager, "tournament": tournament });
    controlled(world, TOURNAMENTS, body).await;
    answered_with(world, StatusCode::CREATED);
    let made = read_whole(world);
    world.tournament = Some(made["id"].as_str().expect("an id told").to_owned());
    world.address = Some(
        made["address"]
            .as_str()
            .expect("an address told")
            .to_owned(),
    );
}

// Not asserted, since whether it was added is the scenario's own Then, and named by no tournament
// where none was made.
/// Asks the control to add the block `name` to the tournament, and keeps the block where it was
/// added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the block was added without telling its
/// id in JSON.
#[given(expr = "the block {string} is added to the tournament through the control")]
#[when(expr = "the block {string} is added to the tournament through the control")]
async fn the_block_is_added(world: &mut TestControlSite, name: String) {
    let tournament = world
        .tournament
        .clone()
        .unwrap_or_else(|| "no-tournament".to_owned());
    let body = json!({ "manager": MANAGER, "tournament": tournament, "name": name });
    controlled(world, BLOCKS, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.block = Some(told_id(world));
    }
}

/// Has the control add the block `name`, played as Advantage, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} played as Advantage is added to the tournament through the control"
)]
async fn the_block_played_as_advantage_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "advantage": true })).await;
}

/// Has the control add the block `name`, with draws allowed, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} with draws allowed is added to the tournament through the control"
)]
async fn the_block_with_draws_allowed_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "drawsAllowed": true })).await;
}

/// A block called `name` played by the rules `rules` says, held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the block's id
/// in JSON.
async fn a_block_by_its_rules(world: &mut TestControlSite, name: &str, rules: Value) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": name,
        "rules": rules,
    });
    controlled(world, BLOCKS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

/// Has the control add the blocks `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// block's id in JSON.
#[given(expr = "the blocks {string} and {string} are added through the control")]
async fn the_blocks_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let body = json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": name });
        controlled(world, BLOCKS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.blocks.insert(name, id);
    }
}

/// Has the control move the block `name` up, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the block {string} is moved up through the control")]
async fn the_block_is_moved_up(world: &mut TestControlSite, name: String) {
    let competition = world.blocks.get(&name).cloned();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": competition,
        "direction": "up",
    });
    controlled(world, COMPETITIONS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}
