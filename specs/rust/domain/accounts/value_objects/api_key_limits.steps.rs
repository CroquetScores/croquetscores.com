//! The steps of `api_key_limits.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/api_key_limits.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::accounts::value_objects::api_key_limits::{
    ApiKeyLimits, ApiKeyLimitsCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<ApiKeyLimits, ValidationError<ApiKeyLimitsCode>>;

/// The limits the scenario gave and made, or why making them was refused, and whether they were
/// the same as the usual limits.
#[derive(Debug, Default, World)]
struct Limits {
    per_minute: Option<f64>,
    per_day: Option<f64>,
    made: Option<Made>,
    same: Option<bool>,
}

impl Limits {
    /// The limits the scenario made, or why making them was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario made no limits.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no limits were made")
    }

    /// The limits the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no limits, or making them was refused.
    fn limits(&self) -> ApiKeyLimits {
        match self.made() {
            Ok(limits) => *limits,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// The old site's kind of number, which is more than the digits a scenario writes: not a number
/// at all, and infinity.
///
/// # Panics
///
/// Where `written` is not a number.
fn number(written: &str) -> f64 {
    match written {
        "NaN" => f64::NAN,
        "Infinity" => f64::INFINITY,
        other => other.parse().expect("a number"),
    }
}

/// Gives the limit of `written` requests a minute.
///
/// # Panics
///
/// Where `written` is not a number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the limit of (\S+) requests a minute$")]
fn the_limit_of_requests_a_minute(world: &mut Limits, written: String) {
    world.per_minute = Some(number(&written));
}

/// Gives the limit of `written` requests a day.
///
/// # Panics
///
/// Where `written` is not a number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the limit of (\S+) requests a day$")]
fn the_limit_of_requests_a_day(world: &mut Limits, written: String) {
    world.per_day = Some(number(&written));
}

/// Makes the limits the scenario gave.
///
/// # Panics
///
/// Where the scenario gave no limit a minute or no limit a day.
#[when("the limits are made")]
fn the_limits_are_made(world: &mut Limits) {
    let per_minute = world.per_minute.expect("no limit a minute was given");
    let per_day = world.per_day.expect("no limit a day was given");
    world.made = Some(ApiKeyLimits::new(per_minute, per_day));
}

#[when("the usual limits are asked for")]
fn the_usual_limits_are_asked_for(world: &mut Limits) {
    world.made = Some(Ok(ApiKeyLimits::usual()));
}

/// Compares the limits made with the usual limits.
///
/// # Panics
///
/// Where no limits were made, or making them was refused.
#[when("they are compared with the usual limits")]
fn they_are_compared_with_the_usual_limits(world: &mut Limits) {
    world.same = Some(world.limits() == ApiKeyLimits::usual());
}

/// Checks that the limits made allow `written` requests a minute.
///
/// # Panics
///
/// Where no limits were made, or making them was refused, or `written` is not a number, or they
/// allow another number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the limits are (\S+) requests a minute$")]
fn the_limits_are_requests_a_minute(world: &mut Limits, written: String) {
    assert_eq!(world.limits().per_minute(), number(&written));
}

/// Checks that the limits made allow `written` requests a day.
///
/// # Panics
///
/// Where no limits were made, or making them was refused, or `written` is not a number, or they
/// allow another number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the limits are (\S+) requests a day$")]
fn the_limits_are_requests_a_day(world: &mut Limits, written: String) {
    assert_eq!(world.limits().per_day(), number(&written));
}

/// Checks that the limits made are the same as the usual limits.
///
/// # Panics
///
/// Where they were not compared with the usual limits, or they are different.
#[then("they are the same limits")]
fn they_are_the_same_limits(world: &mut Limits) {
    assert_eq!(world.same, Some(true));
}

/// Checks that the limits made are different from the usual limits.
///
/// # Panics
///
/// Where they were not compared with the usual limits, or they are the same.
#[then("they are different limits")]
fn they_are_different_limits(world: &mut Limits) {
    assert_eq!(world.same, Some(false));
}

/// Checks that making the limits was not refused.
///
/// # Panics
///
/// Where no limits were made, or making them was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Limits) {
    let _ = world.limits();
}

/// Checks that making the limits was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no limits were made, or they were made, or they were refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Limits, code: String) {
    match world.made() {
        Ok(limits) => panic!("it was made, as {limits:?}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Limits::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/value_objects/api_key_limits.feature"
    )));
}
