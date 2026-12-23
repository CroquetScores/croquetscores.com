//! The steps of the tournament's features about its players, in `support/players.rs`: a side of
//! a pair, anonymised, and the pair with the long partner.

use super::{Tournaments, code_of};
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use cucumber::{given, when};

use super::happened::add_player_as;
use super::{player_id, player_named};

// The side of a pair a step names, as it writes it.
fn side_named(written: &str) -> PairSide {
    match written {
        "first" => PairSide::First,
        "second" => PairSide::Second,
        other => panic!("{other} is no side of a pair"),
    }
}

/// Says the `side` side of the pair `name` was anonymised.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or anonymising the side is refused,
/// or as `happened` does; or the domain panics on it, which `Tournament::anonymise_pair_side` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (first|second) side of the player "([^"]*)" was anonymised$"#)]
fn the_side_of_the_player_was_anonymised(world: &mut Tournaments, side: String, name: String) {
    let id = world.player_of(&name).id().clone();
    let side = side_named(&side);
    world.happened(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, side, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to anonymise the `side` side of the pair `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_pair_side` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the (first|second) side of the player "([^"]*)" is anonymised$"#)]
fn the_side_of_the_player_is_anonymised(world: &mut Tournaments, side: String, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let side = side_named(&side);
    world.ask(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, side, by, at)
            .map_err(code_of)
    });
}

// The pair with the long partner, by the start of its name, which is all of it a scenario can say.
const LONG_PAIR: &str = "Al & ";

/// Says a pair of `first` and a partner of `count` letters was added to the stream's tournament as
/// `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `add_player_as` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} paired with a partner whose name is {int} letters long was added to it as {string}"
)]
fn the_long_pair_was_added(world: &mut Tournaments, first: String, count: usize, id: String) {
    let name = format!("{first} & {}", "b".repeat(count));
    let said = std::mem::take(&mut world.player);
    add_player_as(world, &name, player_id(&id));
    world.player = said;
}

/// Asks the tournament to anonymise the first side of the pair with the long partner.
///
/// # Panics
///
/// Where the tournament has no such pair, or as `ask` says.
#[when("the first side of the pair with the long partner is anonymised")]
fn the_side_of_the_long_pair_is_anonymised(world: &mut Tournaments) {
    let id = world
        .tournament()
        .players()
        .into_iter()
        .find(|player| player.name().as_str().starts_with(LONG_PAIR))
        .expect("the pair with the long partner")
        .id()
        .clone();
    world.ask(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, PairSide::First, by, at)
            .map_err(code_of)
    });
}
