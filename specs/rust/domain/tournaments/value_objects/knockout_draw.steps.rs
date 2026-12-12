//! The steps of `knockout_draw.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/knockout_draw.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::knockout_draw::{
    KnockoutDraw, KnockoutDrawError,
};
use cucumber::{World, given, then, when};

/// The places and best-ofs the scenario gave, and the knockout draw made of them or why it was
/// refused.
#[derive(Debug, Default, World)]
struct KnockoutDraws {
    places: Option<f64>,
    /// What each round is the best of, by the round, the first round being 0.
    rounds: Vec<Option<f64>>,
    made: Option<Result<KnockoutDraw, KnockoutDrawError>>,
}

impl KnockoutDraws {
    /// The knockout draw the scenario made.
    ///
    /// # Panics
    ///
    /// Where no knockout draw was made, or it was refused.
    fn draw(&self) -> &KnockoutDraw {
        match self.made.as_ref().expect("no knockout draw was made") {
            Ok(draw) => draw,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }
}

/// Gives round `round`, counting from 0, a best-of of `games`: by the round, not by the order the
/// scenario says them in, so that the second round can be said before the first.
fn set_round(world: &mut KnockoutDraws, round: usize, games: f64) {
    if world.rounds.len() <= round {
        world.rounds.resize(round + 1, None);
    }
    world.rounds[round] = Some(games);
}

/// Gives the draw `places` places.
///
/// # Panics
///
/// Where `places` is not a number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^a draw of (\S+) places?$")]
fn a_draw_of_places(world: &mut KnockoutDraws, places: String) {
    world.places = Some(places.parse().expect("a number of places"));
}

#[given(expr = "the best-of for each of its {int} rounds is {float}")]
fn the_best_of_for_each_round(world: &mut KnockoutDraws, rounds: usize, games: f64) {
    world.rounds = vec![Some(games); rounds];
}

#[given(expr = "the best-of for the first round is {float}")]
fn the_best_of_for_the_first_round(world: &mut KnockoutDraws, games: f64) {
    set_round(world, 0, games);
}

#[given(expr = "the best-of for the second round is {float}")]
fn the_best_of_for_the_second_round(world: &mut KnockoutDraws, games: f64) {
    set_round(world, 1, games);
}

#[given("no best-ofs")]
fn no_best_ofs(world: &mut KnockoutDraws) {
    world.rounds.clear();
}

/// Makes the knockout draw of the places and best-ofs given.
///
/// # Panics
///
/// Where no places were given, or a round before one that was given a best-of was given none.
#[when("the knockout draw is made")]
fn the_knockout_draw_is_made(world: &mut KnockoutDraws) {
    let places = world.places.expect("no places were given");
    let rounds: Vec<f64> = world
        .rounds
        .iter()
        .enumerate()
        .map(|(round, games)| games.unwrap_or_else(|| panic!("round {round} was not given")))
        .collect();
    world.made = Some(KnockoutDraw::new(places, &rounds));
}

/// Checks that the draw has `places` places.
///
/// # Panics
///
/// Where it has another number, or, as `draw` says, no knockout draw was made or it was refused.
#[then(expr = "the draw has {int} places")]
fn the_draw_has_places(world: &mut KnockoutDraws, places: u64) {
    assert_eq!(world.draw().places(), places);
}

/// Checks that the first round is the best of `games`.
///
/// # Panics
///
/// Where the draw has no rounds, or the first is the best of another number, or, as `draw` says, no
/// knockout draw was made or it was refused.
#[then(expr = "the first round is the best of {int}")]
fn the_first_round_is_the_best_of(world: &mut KnockoutDraws, games: u64) {
    assert_eq!(world.draw().rounds()[0].count(), games);
}

/// Checks that the second round is the best of `games`.
///
/// # Panics
///
/// Where the draw has fewer than two rounds, or the second is the best of another number, or, as
/// `draw` says, no knockout draw was made or it was refused.
#[then(expr = "the second round is the best of {int}")]
fn the_second_round_is_the_best_of(world: &mut KnockoutDraws, games: u64) {
    assert_eq!(world.draw().rounds()[1].count(), games);
}

/// Checks that making the knockout draw was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no knockout draw was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut KnockoutDraws, code: String) {
    match world.made.as_ref().expect("no knockout draw was made") {
        Ok(draw) => panic!("it was made, as {draw:?}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        KnockoutDraws::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/knockout_draw.feature"
            )),
    );
}
