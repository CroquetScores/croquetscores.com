//! The steps of the tournament's features about its players, in `support/players.rs`: what the
//! tournament recorded of its players.

use super::{Tournaments, first_recorded_is};
use croquetscores_domain::events::Event;
use cucumber::then;

/// Checks that the first thing the tournament recorded is a player being added.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being added")]
fn the_first_thing_it_recorded_is_a_player_being_added(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerAdded(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being updated")]
fn the_first_thing_it_recorded_is_a_player_being_updated(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerUpdatedV2(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated, and that it says
/// the account `account` caused it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first thing it recorded is a player being updated, caused by the account {string}"
)]
fn the_first_thing_it_recorded_is_a_player_being_updated_by(
    world: &mut Tournaments,
    account: String,
) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerUpdatedV2(updated)
            if updated.created_by.as_deref() == Some(account.as_str()))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated, in the kind of
/// update that can say no account caused it, and that it says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being updated, caused by no account")]
fn the_first_thing_it_recorded_is_a_player_being_updated_by_nobody(world: &mut Tournaments) {
    first_recorded_is(
        world,
        |event| matches!(event, Event::TournamentPlayerUpdatedV2(updated) if updated.created_by.is_none()),
    );
}

/// Checks that the first thing the tournament recorded is a player being anonymised.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being anonymised")]
fn the_first_thing_it_recorded_is_a_player_being_anonymised(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerAnonymised(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being archived")]
fn the_first_thing_it_recorded_is_a_player_being_archived(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerArchived(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being restored.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being restored")]
fn the_first_thing_it_recorded_is_a_player_being_restored(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerRestored(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerMoved(_))
    });
}

/// Checks that the first thing the tournament recorded is its players being spaced out.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_it_recorded_is_the_players_being_spaced_out(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayersSpacedOut(_))
    });
}

/// Checks that the second thing the tournament recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a player being
/// moved.
#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TournamentPlayerMoved(_))),
        "{recorded:?}"
    );
}
