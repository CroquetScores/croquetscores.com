//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: the players entered in a block, their
//! games, and the block archived and restored.

use super::super::{
    CARRIED_FORWARD, COMPETITIONS_ARCHIVED, COMPETITIONS_RESTORED, ENTERED, ENTERED_MOVED, GAMES,
    GAMES_ARCHIVED, GAMES_WITHDRAWN, MANAGER, PLAYERS, Played, REMOVED, TestControlSite, WITHDRAWN,
    answered_with, controlled, in_the_block, the_block, the_tournament, told_id,
};
use axum::http::StatusCode;
use cucumber::{given, when};
use serde_json::{Value, json};

/// Each added to the tournament and entered in the block, and held to have been both.
///
/// # Panics
///
/// Where no site was started, or the control's answer to adding or entering either player is not
/// `201 Created` telling an id in JSON.
#[given(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
#[when(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
async fn the_players_are_added_and_entered(
    world: &mut TestControlSite,
    first: String,
    second: String,
) {
    for name in [first, second] {
        let tournament_player = a_player_is_added(world, &name).await;
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "competition": the_block(world),
            "player": tournament_player,
        });
        controlled(world, ENTERED, body).await;
        answered_with(world, StatusCode::CREATED);
        let entered = told_id(world);
        world.players.insert(
            name,
            Played {
                tournament: tournament_player,
                entered: Some(entered),
            },
        );
    }
}

/// Has the control add the players `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// As `a_player_is_added` does: where no site was started, or the control's answer is not
/// `201 Created` telling the player's id.
#[given(expr = "the players {string} and {string} are added through the control")]
async fn the_players_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let tournament = a_player_is_added(world, &name).await;
        world.players.insert(
            name,
            Played {
                tournament,
                entered: None,
            },
        );
    }
}

/// A player called `name` added to the tournament, held to have been added, and the id it was
/// given.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the player's id
/// in JSON.
async fn a_player_is_added(world: &mut TestControlSite, name: &str) -> String {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": { "name": name },
    });
    controlled(world, PLAYERS, body).await;
    answered_with(world, StatusCode::CREATED);
    told_id(world)
}

// Not asserted, since what the site answers is the scenario's own Then where it is a When, and
// the game is kept to be withdrawn or archived where it was added.
/// Asks the control to add a game Ann won from Bea `winner` to `loser` in the block, and keeps the
/// game where it was added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the game was added without telling its id
/// in JSON.
#[given(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
#[when(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
async fn ann_beat_bea(world: &mut TestControlSite, winner: u32, loser: u32) {
    let body = a_game(world, winner, loser);
    controlled(world, GAMES, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.game = Some(told_id(world));
    }
}

/// Added at the moment `at`, which the site is told, and held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} to {int} in the block at {string} through the control"
)]
async fn ann_beat_bea_at(world: &mut TestControlSite, winner: u32, loser: u32, at: String) {
    let mut body = a_game(world, winner, loser);
    body["at"] = Value::from(at);
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Each side said as the hoops it made of its target, as an Advantage game is, and held to have
/// been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} of {int} to {int} of {int} in the block through the control"
)]
async fn ann_beat_bea_by_advantage(
    world: &mut TestControlSite,
    winner_hoops: u32,
    winner_target: u32,
    loser_hoops: u32,
    loser_target: u32,
) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerHoops": winner_hoops,
        "winnerTarget": winner_target,
        "loser": in_the_block(world, "Bea"),
        "loserHoops": loser_hoops,
        "loserTarget": loser_target,
    });
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// A game Ann won from Bea in the block, each score written as the dialog writes it.
fn a_game(world: &TestControlSite, winner: u32, loser: u32) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerScore": winner.to_string(),
        "loser": in_the_block(world, "Bea"),
        "loserScore": loser.to_string(),
    })
}

/// Between two made-up players, which no block has.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a game between two players who are not in the block is added through the control")]
async fn a_game_between_players_not_in_the_block(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": "11111111-1111-4111-8111-111111111111",
        "winnerScore": "26",
        "loser": "22222222-2222-4222-8222-222222222222",
        "loserScore": "20",
    });
    controlled(world, GAMES, body).await;
}

/// Has the control withdraw the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is withdrawn through the control")]
async fn the_score_is_withdrawn(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_WITHDRAWN, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control archive the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is archived through the control")]
async fn the_score_is_archived(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_ARCHIVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// The game the control added last, named as withdrawing or archiving it names it.
///
/// # Panics
///
/// Where the control added no game.
fn the_game(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "game": world.game.clone().expect("No game was added."),
    })
}

/// Asks the control to withdraw Bea from the block.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("Bea is withdrawn from the block through the control")]
async fn bea_is_withdrawn(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, WITHDRAWN, body).await;
}

/// Has the control move Bea up in the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is moved up in the block through the control")]
async fn bea_is_moved_up_in_the_block(world: &mut TestControlSite) {
    let mut body = bea_in_the_block(world);
    body["direction"] = Value::from("up");
    controlled(world, ENTERED_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control remove Bea from the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is removed from the block through the control")]
async fn bea_is_removed(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, REMOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control give Ann a carry forward of `wins` match wins, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "Ann is given a carry forward of {int} match wins through the control")]
async fn ann_is_given_a_carry_forward(world: &mut TestControlSite, wins: u32) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Ann"),
        "counts": { "matchWins": wins },
    });
    controlled(world, CARRIED_FORWARD, body).await;
    answered_with(world, StatusCode::OK);
}

/// Bea as the block knows her.
fn bea_in_the_block(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Bea"),
    })
}

/// Asks the control to archive the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given("the block is archived through the control")]
#[when("the block is archived through the control")]
async fn the_block_is_archived(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_ARCHIVED, body).await;
}

/// Asks the control to restore the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("the block is restored through the control")]
async fn the_block_is_restored(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_RESTORED, body).await;
}

/// The block the control added last, named as archiving or restoring it names it.
fn the_block_named(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
    })
}
