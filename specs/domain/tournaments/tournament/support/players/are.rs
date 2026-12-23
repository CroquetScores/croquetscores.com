//! The steps of the tournament's features about its players, in `support/players.rs`: what the
//! players are.

use super::Tournaments;
use cucumber::then;

use super::player_named;

/// Checks that the tournament has no players.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then("the tournament has no players")]
fn the_tournament_has_no_players(world: &mut Tournaments) {
    assert!(world.tournament().players().is_empty());
}

/// Checks that the tournament has the player `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has the player {string}")]
fn the_tournament_has_the_player(world: &mut Tournaments, name: String) {
    player_named(world.tournament(), &name);
}

/// Checks that the tournament has no player called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has no player {string}")]
fn the_tournament_has_no_player(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .players()
            .iter()
            .all(|player| player.name().as_str() != name)
    );
}

/// Checks that the tournament's player `name` is known by the id `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is known
/// by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is known by {string}")]
fn the_tournaments_player_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(player_named(world.tournament(), &name).id().value(), id);
}

/// Checks that the tournament's player `name` represents `representing`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player
/// represents another or nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} represents {string}")]
fn the_tournaments_player_represents(world: &mut Tournaments, name: String, representing: String) {
    assert_eq!(
        player_named(world.tournament(), &name).representing(),
        Some(representing.as_str())
    );
}

/// Checks that the tournament's player `name` flies the flag `flag`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player flies
/// another flag or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} flies the flag {string}")]
fn the_tournaments_player_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks that the tournament's player `name` has the world ranking name `known`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another world ranking name or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the world ranking name {string}")]
fn the_tournaments_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    known: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the tournament's player `name` is tied to the world ranking player `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is tied
/// to another world ranking player or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is tied to the world ranking player {string}")]
fn the_tournaments_player_is_tied_to(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(
        player_named(world.tournament(), &name).world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks that the tournament's player `name` is tied to no world ranking player.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is tied
/// to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is tied to no world ranking player")]
fn the_tournaments_player_is_tied_to_nobody(world: &mut Tournaments, name: String) {
    assert_eq!(
        player_named(world.tournament(), &name).world_ranking_player_id(),
        None
    );
}

/// Checks that the tournament's player `name` has the handicap `handicap`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another handicap or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the handicap {string}")]
fn the_tournaments_player_has_the_handicap(
    world: &mut Tournaments,
    name: String,
    handicap: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name).handicap(),
        Some(handicap.as_str())
    );
}

/// Checks that the tournament's player `name` has no handicap.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has a
/// handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has no handicap")]
fn the_tournaments_player_has_no_handicap(world: &mut Tournaments, name: String) {
    // Said of a player added with none, so that a handicap given to another player by an update
    // and landing on this one is seen.
    assert_eq!(player_named(world.tournament(), &name).handicap(), None);
}

/// Checks that the tournament's player `name` has the slug `slug`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the slug {string}")]
fn the_tournaments_player_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(
        player_named(world.tournament(), &name).slug().as_str(),
        slug
    );
}

/// Checks that the tournament's player `name` has the order `order`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the order {int}")]
fn the_tournaments_player_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(player_named(world.tournament(), &name).order(), order);
}

/// Checks that the tournament's player `name` is, or is not, archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is not
/// what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's player "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_player_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        player_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

/// Checks that the tournament's player at `index`, the first being 0, is called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player there, or the one there is called
/// otherwise.
fn nth_player_is(world: &Tournaments, index: usize, name: &str) {
    let players = world.tournament().players();
    assert_eq!(
        players.get(index).map(|player| player.name().as_str()),
        Some(name)
    );
}

/// Checks that the tournament's first player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no first player, or the first is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's first player is {string}")]
fn the_tournaments_first_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 0, &name);
}

/// Checks that the tournament's second player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no second player, or the second is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's second player is {string}")]
fn the_tournaments_second_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 1, &name);
}

/// Checks that the tournament's third player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no third player, or the third is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's third player is {string}")]
fn the_tournaments_third_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 2, &name);
}
