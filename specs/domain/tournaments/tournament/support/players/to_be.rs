//! The steps of the tournament's features about its players, in `support/players.rs`: what a
//! player is to be added as or updated to, and the world ranking player they are tied to.

use super::Tournaments;
use croquetscores_domain::tournaments::tournament::RenameToFollow;
use cucumber::{given, when};

#[given(expr = "the tournament player id {string}")]
fn the_tournament_player_id(world: &mut Tournaments, id: String) {
    world.player.id = Some(id);
}

#[given(expr = "the player is to represent {string}")]
fn the_player_is_to_represent(world: &mut Tournaments, representing: String) {
    world.player.representing = Some(representing);
}

#[given(expr = "the player is to fly the flag {string}")]
fn the_player_is_to_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.player.flag = Some(flag);
}

#[given(expr = "the player is to have the handicap {string}")]
fn the_player_is_to_have_the_handicap(world: &mut Tournaments, handicap: String) {
    world.player.handicap = Some(handicap);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn the_player_is_to_have_the_world_ranking_name(world: &mut Tournaments, name: String) {
    world.player.world_ranking_name = Some(name);
}

/// Says the player is to be tied to nobody, whatever the scenario said before.
#[given("the player is to be tied to no world ranking player")]
fn the_player_is_to_be_tied_to_nobody(world: &mut Tournaments) {
    world.player.world_ranking_player_id = None;
}

#[given(expr = "the world ranking player renamed was called {string}")]
fn the_world_ranking_player_renamed_was_called(world: &mut Tournaments, was: String) {
    world.renamed_was = was;
}

/// Says the rankings knew the player called `name` by name as the world ranking player renamed.
///
/// # Panics
///
/// As `Tournaments::player_of` says: where the stream makes no tournament, or it has no player
/// called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the rankings knew the player {string} by name as the world ranking player renamed")]
fn the_rankings_knew_the_player_by_name(world: &mut Tournaments, name: String) {
    let id = world.player_of(&name).id().value().to_owned();
    world.known_by_name.push(id);
}

/// Says the rankings renamed the world ranking player whose id is `id` to `renamed`, and the
/// stream's tournament followed it.
///
/// # Panics
///
/// As `Tournaments::happened` says: where the stream makes no tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the rename of {string} to {string} was followed")]
fn the_rename_was_followed(world: &mut Tournaments, id: String, renamed: String) {
    let (was, known_by_name) = (world.renamed_was.clone(), world.known_by_name.clone());
    world.happened(|tournament, _, at| {
        tournament.follow_world_ranking_rename(
            &RenameToFollow {
                world_ranking_player_id: &id,
                was: &was,
                name: &renamed,
                known_by_name: &known_by_name,
            },
            at,
        );
        Ok(())
    });
}

/// Has the tournament follow the rankings' rename of the world ranking player whose id is `id` to
/// `renamed`, which nobody asks for.
///
/// # Panics
///
/// Where the scenario has no tournament or names no moment, as `Tournaments::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the rename of {string} to {string} is followed")]
fn the_rename_is_followed(world: &mut Tournaments, id: String, renamed: String) {
    let (was, known_by_name) = (world.renamed_was.clone(), world.known_by_name.clone());
    world.ask(|tournament, _, at| {
        tournament.follow_world_ranking_rename(
            &RenameToFollow {
                world_ranking_player_id: &id,
                was: &was,
                name: &renamed,
                known_by_name: &known_by_name,
            },
            at,
        );
        Ok(())
    });
}

#[given(expr = "the player is to be tied to the world ranking player {string}")]
fn the_player_is_to_be_tied_to(world: &mut Tournaments, id: String) {
    world.player.world_ranking_player_id = Some(id);
}

#[given(expr = "the update ties the player to the world ranking player {string}")]
fn the_update_ties_the_player_to(world: &mut Tournaments, id: String) {
    world.player_update.world_ranking_player_id = Some(id);
}

#[given(expr = "the change ties the player to the world ranking player {string}")]
fn the_change_ties_the_player_to(world: &mut Tournaments, id: String) {
    world.change_ties_to = Some(id);
}
