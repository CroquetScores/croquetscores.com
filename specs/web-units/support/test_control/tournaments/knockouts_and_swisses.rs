//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: knockouts and Swisses.

use super::super::{
    ENTERED, KNOCKOUTS, LOSERS_KNOCKOUTS, MANAGER, SWISSES, TestControlSite, answered_with,
    controlled, the_block, the_tournament, told_id,
};
use axum::http::StatusCode;
use cucumber::{given, when};
use serde_json::json;

/// With a round for each halving of its places, each the best of one, and held to have been
/// added.
///
/// # Panics
///
/// Where the knockout is of no places, no site was started, or the control's answer is not
/// `201 Created` telling the knockout's id in JSON.
#[when(expr = "a knockout of {int} places is added through the control")]
#[given(expr = "a knockout of {int} places is added through the control")]
async fn a_knockout_is_added(world: &mut TestControlSite, places: u32) {
    let rounds: Vec<u32> = (0..places.ilog2()).map(|_| 1).collect();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Knockout A",
        "places": places,
        "rounds": rounds,
    });
    controlled(world, KNOCKOUTS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

// The bye is the tournament player no tournament has.
/// Has the control enter a bye in the knockout, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[when("a bye is entered in the knockout through the control")]
async fn a_bye_is_entered(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": "tournament-player/00000000-0000-0000-0000-000000000000",
    });
    controlled(world, ENTERED, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Asks the control to add a Swiss to the tournament.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a Swiss is added through the control")]
async fn a_swiss_is_added(world: &mut TestControlSite) {
    let body =
        json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": "Swiss A" });
    controlled(world, SWISSES, body).await;
}

/// Asks the control to add a losers knockout of the knockout's first round.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a losers knockout of the first round of the knockout is added through the control")]
async fn a_losers_knockout_is_added(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Losers A",
        "from": the_block(world),
        "round": 0,
    });
    controlled(world, LOSERS_KNOCKOUTS, body).await;
}
