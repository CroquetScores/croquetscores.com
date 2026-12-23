//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: the players of a tournament.

use super::super::{
    MANAGER, PAIRS, PLAYERS_ANONYMISED, PLAYERS_ARCHIVED, PLAYERS_MOVED, PLAYERS_UPDATED,
    TestControlSite, WORLD_RANKING_NAMES, answered_with, controlled, in_the_tournament,
    the_tournament,
};
use axum::http::StatusCode;
use cucumber::when;
use serde_json::json;

/// Asks the control to archive the player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "{string} is archived through the control")]
async fn a_player_is_archived(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
    });
    controlled(world, PLAYERS_ARCHIVED, body).await;
}

/// Asks the control to anonymise the player `name`, as the manager, with a comment.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "{string} is anonymised through the control")]
async fn a_player_is_anonymised(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "players": [{
            "tournament": the_tournament(world),
            "player": in_the_tournament(world, &name),
        }],
        "comment": "Please take my name off the site.",
    });
    controlled(world, PLAYERS_ANONYMISED, body).await;
}

/// Has the control move the player `name` up in the tournament, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is moved up in the tournament through the control")]
async fn a_player_is_moved_up(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "direction": "up",
    });
    controlled(world, PLAYERS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Known by the new name from then on.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is renamed to {string} through the control")]
async fn a_player_is_renamed(world: &mut TestControlSite, name: String, renamed: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "details": { "name": renamed },
    });
    controlled(world, PLAYERS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
    if let Some(played) = world.players.get(&name).cloned() {
        world.players.insert(renamed, played);
    }
}

/// Has the control pair the players `first` and `second`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} and {string} are paired through the control")]
async fn two_players_are_paired(world: &mut TestControlSite, first: String, second: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "first": in_the_tournament(world, &first),
        "second": in_the_tournament(world, &second),
    });
    controlled(world, PAIRS, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to change the world ranking name of the player `name` to `to`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "the world ranking name of {string} is changed to {string} through the control")]
async fn the_world_ranking_name_is_changed(world: &mut TestControlSite, name: String, to: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "name": to,
    });
    controlled(world, WORLD_RANKING_NAMES, body).await;
}
