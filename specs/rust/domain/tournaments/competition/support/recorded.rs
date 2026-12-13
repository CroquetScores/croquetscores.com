//! The steps of `competition.steps.rs` that check what the competition recorded when it was last
//! asked something: how many events, and what the first or second of them was.

use croquetscores_domain::events::Event;
use cucumber::then;

use super::Competitions;

/// Checks that the competition recorded `count` events.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it recorded another number of
/// events.
#[then(regex = r"^it has recorded (\d+) events?$")]
fn it_has_recorded_events(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().recorded().len(), count);
}

/// Checks that the first thing the competition recorded is a player being entered.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being entered")]
fn the_first_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

/// Checks that the second thing the competition recorded is a player being entered.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the second thing it recorded is
/// something else or nothing.
#[then("the second thing it recorded is a player being entered")]
fn the_second_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

/// Checks that the first thing the competition recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

/// Checks that the second thing the competition recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the second thing it recorded is
/// something else or nothing.
#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

/// Checks that the first thing the competition recorded is a player being removed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being removed")]
fn the_first_thing_is_a_player_being_removed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerRemoved(_))
    ));
}

/// Checks that the first thing the competition recorded is a player withdrawing.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player withdrawing")]
fn the_first_thing_is_a_player_withdrawing(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawn(_))
    ));
}

/// Checks that the first thing the competition recorded is a player's withdrawal being reversed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player's withdrawal being reversed")]
fn the_first_thing_is_a_players_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawalReversed(_))
    ));
}

/// Checks that the first thing the competition recorded is a game's withdrawal being reversed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a game's withdrawal being reversed")]
fn the_first_thing_is_a_games_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionGameWithdrawalReversed(_))
    ));
}

/// Checks that the first thing the competition recorded is a player's carry forward being changed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player's carry forward being changed")]
fn the_first_thing_is_a_players_carry_forward_being_changed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerCarryForwardChanged(_))
    ));
}

/// Checks that the first thing the competition recorded is the players being spaced out.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_is_the_players_being_spaced_out(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayersSpacedOut(_))
    ));
}

/// Checks that the first thing the competition recorded is a game being added, archived, restored,
/// moved or corrected, as `what` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the first thing it recorded is a game being (added|archived|restored|moved|corrected)$"
)]
fn the_first_thing_is_a_game_being(world: &mut Competitions, what: String) {
    let first = world.competition().recorded().first();
    let matched = match what.as_str() {
        "added" => matches!(first, Some(Event::CompetitionGameAdded(_))),
        "archived" => matches!(first, Some(Event::CompetitionGameArchived(_))),
        "restored" => matches!(first, Some(Event::CompetitionGameRestored(_))),
        "moved" => matches!(first, Some(Event::CompetitionGameMoved(_))),
        _ => matches!(first, Some(Event::CompetitionGameCorrected(_))),
    };
    assert!(
        matched,
        "the first thing recorded is not a game being {what}"
    );
}
