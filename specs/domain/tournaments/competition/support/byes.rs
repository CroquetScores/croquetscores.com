//! The steps of `competition.steps.rs` about a competition's byes: entering, removing and moving
//! them, and what the competition holds of them after.

use croquetscores_domain::tournaments::competition::CompetitionPlayer;
use cucumber::{given, then, when};

use super::{Competitions, direction_named, place_named};

/// Enters a bye in the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to enter it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given("a bye was entered in it")]
fn a_bye_was_entered_in_it(world: &mut Competitions) {
    let told = world.told();
    world.happened(|competition, by, at| competition.enter_bye(&told, by, at));
}

/// Asks the competition to enter a bye.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when("a bye is entered")]
fn a_bye_is_entered(world: &mut Competitions) {
    let told = world.told();
    world.ask(|competition, by, at| competition.enter_bye(&told, by, at));
}

/// Asks the competition to enter a bye in the place named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^a bye is entered in the (first|second|third|fourth|fifth) place$")]
fn a_bye_is_entered_in_the_place(world: &mut Competitions, place: String) {
    let place = i64::from(place_named(&place)) + 1;
    let told = world.told();
    world.ask(|competition, by, at| competition.enter_bye_in_place(place, &told, by, at));
}

/// Removes the bye with the order `order` from the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to remove it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r"^the bye with the order (\d+) was removed from it$")]
fn the_bye_was_removed_from_it(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

/// Asks the competition to remove the bye with the order `order`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r"^the bye with the order (\d+) is removed$")]
fn the_bye_is_removed(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

/// Asks the competition to move the bye with the order `order` up or down.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^the bye with the order (\d+) is moved (up|down)$")]
fn the_bye_is_moved(world: &mut Competitions, order: i64, direction: String) {
    let direction = direction_named(&direction);
    let told = world.told();
    world.ask(|competition, by, at| competition.move_bye(order, direction, &told, by, at));
}

/// Asks the competition to put the bye with the order `order` in the place named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r"^the bye with the order (\d+) is put in the (first|second|third|fourth|fifth) place$"
)]
fn the_bye_is_put_in_the_place(world: &mut Competitions, order: i64, place: String) {
    let place = i64::from(place_named(&place)) + 1;
    let told = world.told();
    world.ask(|competition, by, at| competition.place_bye(order, place, &told, by, at));
}

/// Checks that the competition has `count` byes.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of byes.
#[then(regex = r"^the competition has (\d+) byes?$")]
fn the_competition_has_byes(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().bye_orders().len(), count);
}

/// Checks that the competition's first bye has the order `order`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no bye, or its first bye
/// has another order.
#[then(regex = r"^the competition's bye has the order (\d+)$")]
fn the_competitions_bye_has_the_order(world: &mut Competitions, order: i64) {
    assert_eq!(
        world.competition().bye_orders().first().copied(),
        Some(order)
    );
}

/// The competition's first bye, among its players.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no bye; or where the
/// domain panics on listing the players and byes, which `Competition::all_players` says never
/// happens in practice.
fn the_bye(world: &Competitions) -> CompetitionPlayer {
    world
        .competition()
        .all_players()
        .into_iter()
        .find(CompetitionPlayer::is_bye)
        .expect("the competition has a bye")
}

/// Checks that the competition's bye has the id written `written`.
///
/// # Panics
///
/// Where the competition has no bye, as `the_bye` says, or its bye has another id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's bye has the id "([^"]*)"$"#)]
fn the_competitions_bye_has_the_id(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).id().to_string(), written);
}

/// Checks that the competition's bye is of the tournament player written `written`.
///
/// # Panics
///
/// Where the competition has no bye, as `the_bye` says, or its bye is of another tournament player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's bye is the tournament player "([^"]*)"$"#)]
fn the_competitions_bye_is_the_tournament_player(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).tournament_player().to_string(), written);
}
