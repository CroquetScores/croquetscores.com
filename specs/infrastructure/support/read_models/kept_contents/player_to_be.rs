//! The world and steps of what a tournament holds, in `support/read_models/kept_contents.rs`: what
//! a player is to be.

use crate::held_tournaments::HeldTournaments;
use croquetscores_domain::tournaments::tournament::RenameToFollow;
use cucumber::given;
use serde_json::json;

/// Says the player `called` is to have the world ranking name `ranked` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut HeldTournaments, called: String, ranked: String) {
    world.player_to_be(&called)["worldRankingName"] = json!(ranked);
}

/// Says the player `called` is to be tied to the world ranking player whose id is `id` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} is to be tied to the world ranking player whose id is {string}"
)]
fn to_be_tied_to(world: &mut HeldTournaments, called: String, id: String) {
    world.player_to_be(&called)["worldRankingPlayerId"] = json!(id);
}

/// Follows into the tournament `tournament` the rankings renaming the world ranking player whose id
/// is `id` to `name`, as an import that kept the rename would.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the events it records cannot be
/// projected, as `HeldTournaments::done_to` says.
#[given(expr = "the rename of {string} to {string} is followed in {string}")]
async fn the_rename_is_followed_in(
    world: &mut HeldTournaments,
    id: String,
    name: String,
    tournament: String,
) {
    world
        .done_to(&tournament, |each, _, at| {
            // Only players tied to them, as nothing here says who the rankings knew by name.
            each.follow_world_ranking_rename(
                &RenameToFollow {
                    world_ranking_player_id: &id,
                    was: "",
                    name: &name,
                    known_by_name: &[],
                },
                at,
            );
            Ok(())
        })
        .await;
}

/// Says the player `called` is to have the handicap `handicap` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut HeldTournaments, called: String, handicap: String) {
    world.player_to_be(&called)["handicap"] = json!(handicap);
}

/// Says the player `called` is to represent `representing` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to represent {string}")]
fn to_represent(world: &mut HeldTournaments, called: String, representing: String) {
    world.player_to_be(&called)["representing"] = json!(representing);
}

/// Says the player `called` is to fly the flag `flag` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut HeldTournaments, called: String, flag: String) {
    world.player_to_be(&called)["flag"] = json!(flag);
}
