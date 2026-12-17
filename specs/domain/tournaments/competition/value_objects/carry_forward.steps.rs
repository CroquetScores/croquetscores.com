//! The steps of `carry_forward.feature`, carried out against
//! `src/crates/domain/src/tournaments/competition/value_objects/carry_forward.rs`. Not a harness
//! of cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForward, CarryForwardCode, CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<CarryForward, ValidationError<CarryForwardCode>>;

/// The counts a carry forward is to have, the carry forward made or what it was refused for, and
/// the two carry forwards compared.
#[derive(Debug, Default, World)]
struct Worlds {
    counts: CarryForwardCounts,
    made: Option<Made>,
    one: Option<CarryForward>,
    other: Option<CarryForward>,
    same: Option<bool>,
}

/// The count called `words` in the feature.
///
/// # Panics
///
/// Where there is no count called `words`.
fn count_called(words: &str) -> CarryForwardCount {
    match words {
        "match wins" => CarryForwardCount::MatchWins,
        "match losses" => CarryForwardCount::MatchLosses,
        "game wins" => CarryForwardCount::GameWins,
        "game losses" => CarryForwardCount::GameLosses,
        "hoops for" => CarryForwardCount::HoopsFor,
        "hoops against" => CarryForwardCount::HoopsAgainst,
        "net SF%" => CarryForwardCount::NetSf,
        other => panic!("there is no count called {other}"),
    }
}

fn counts_of(count: CarryForwardCount, value: f64) -> CarryForwardCounts {
    let mut counts = CarryForwardCounts::default();
    set(&mut counts, count, value);
    counts
}

fn set(counts: &mut CarryForwardCounts, count: CarryForwardCount, value: f64) {
    let place = match count {
        CarryForwardCount::MatchWins => &mut counts.match_wins,
        CarryForwardCount::MatchLosses => &mut counts.match_losses,
        CarryForwardCount::GameWins => &mut counts.game_wins,
        CarryForwardCount::GameLosses => &mut counts.game_losses,
        CarryForwardCount::HoopsFor => &mut counts.hoops_for,
        CarryForwardCount::HoopsAgainst => &mut counts.hoops_against,
        CarryForwardCount::NetSf => &mut counts.net_sf,
    };
    *place = Some(value);
}

impl Worlds {
    /// The carry forward the scenario made.
    ///
    /// # Panics
    ///
    /// Where no carry forward has been made, or it was refused.
    fn carry_forward(&self) -> &CarryForward {
        match self.made.as_ref().expect("no carry forward was made") {
            Ok(made) => made,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the carry forward is to have (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"
)]
fn the_carry_forward_is_to_have(world: &mut Worlds, count: String, value: String) {
    set(
        &mut world.counts,
        count_called(&count),
        value.parse().expect("a number"),
    );
}

#[given("the carry forward is to have no counts")]
fn the_carry_forward_is_to_have_no_counts(world: &mut Worlds) {
    world.counts = CarryForwardCounts::default();
}

/// Makes a carry forward with `value` of the count called `count`, to be compared.
///
/// # Panics
///
/// Where the domain refuses the carry forward.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^a carry forward made with (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"
)]
fn a_carry_forward_made_with(world: &mut Worlds, count: String, value: String) {
    let counts = counts_of(count_called(&count), value.parse().expect("a number"));
    world.one = Some(CarryForward::new(counts).expect("a carry forward"));
}

/// Makes another carry forward with `value` of the count called `count`, to be compared with the
/// first.
///
/// # Panics
///
/// Where the domain refuses the carry forward.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^another carry forward made with (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"
)]
fn another_carry_forward_made_with(world: &mut Worlds, count: String, value: String) {
    let counts = counts_of(count_called(&count), value.parse().expect("a number"));
    world.other = Some(CarryForward::new(counts).expect("a carry forward"));
}

#[given("another carry forward made with no counts")]
fn another_carry_forward_made_with_no_counts(world: &mut Worlds) {
    world.other = Some(CarryForward::none());
}

#[when("the carry forward is made")]
fn the_carry_forward_is_made(world: &mut Worlds) {
    world.made = Some(CarryForward::new(world.counts));
}

#[when("a carry forward of no counts is made")]
fn a_carry_forward_of_no_counts_is_made(world: &mut Worlds) {
    world.counts = CarryForwardCounts::default();
    world.made = Some(CarryForward::new(world.counts));
}

/// Compares the two carry forwards.
///
/// # Panics
///
/// Where the first carry forward to be compared has not been made.
#[when("the carry forwards are compared")]
fn the_carry_forwards_are_compared(world: &mut Worlds) {
    let one = world.one.expect("no carry forward was made to compare");
    world.same = Some(Some(one) == world.other);
}

/// Checks the carry forward has `value` of the count called `count`.
///
/// # Panics
///
/// Where the carry forward has some other value of it, or none, or no carry forward has been made,
/// or it was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^its (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) are (-?\d+(?:\.\d+)?)$"
)]
fn its_count_are(world: &mut Worlds, count: String, value: String) {
    let expected: f64 = value.parse().expect("a number");
    let found = world.carry_forward().of(count_called(&count));
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count carried forward is small, which a float holds exactly"
    )]
    let found = found.map(|found| found as f64);
    assert_eq!(found, Some(expected));
}

/// Checks the carry forward has nothing of the count called `count`.
///
/// # Panics
///
/// Where the carry forward has a value of it, or no carry forward has been made, or it was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^its (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) are nothing$"
)]
fn its_count_are_nothing(world: &mut Worlds, count: String) {
    assert_eq!(world.carry_forward().of(count_called(&count)), None);
}

/// Checks the carry forward carries nothing forward.
///
/// # Panics
///
/// Where it carries something forward, or no carry forward has been made, or it was refused.
#[then("it carries nothing forward")]
fn it_carries_nothing_forward(world: &mut Worlds) {
    assert!(!world.carry_forward().carries_anything());
}

/// Checks the carry forward carries something forward.
///
/// # Panics
///
/// Where it carries nothing forward, or no carry forward has been made, or it was refused.
#[then("it carries something forward")]
fn it_carries_something_forward(world: &mut Worlds) {
    assert!(world.carry_forward().carries_anything());
}

/// Checks the two carry forwards compared are the same.
///
/// # Panics
///
/// Where they are different, or they have not been compared.
#[then("they are the same carry forward")]
fn they_are_the_same_carry_forward(world: &mut Worlds) {
    assert_eq!(world.same, Some(true));
}

/// Checks the two carry forwards compared are different.
///
/// # Panics
///
/// Where they are the same, or they have not been compared.
#[then("they are different carry forwards")]
fn they_are_different_carry_forwards(world: &mut Worlds) {
    assert_eq!(world.same, Some(false));
}

/// Checks making the carry forward was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where the carry forward was made, or was refused for breaking another rule, or no carry forward
/// has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no carry forward was made") {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/tournaments/competition/value_objects/carry_forward.feature"
    )));
}
