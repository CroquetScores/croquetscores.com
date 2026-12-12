//! The steps of `read_only_date.feature`, carried out against
//! `rust/crates/domain/src/read_only_date.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::read_only_date::{ReadOnlyDate, ReadOnlyDateError};
use cucumber::{World, given, then, when};

type Made = Result<ReadOnlyDate, ReadOnlyDateError>;

/// The moments the scenario gave, the read-only dates made of them, and what came of those.
#[derive(Debug, Default, World)]
struct Moments {
    count: Option<i64>,
    other_count: Option<i64>,
    made: Option<Made>,
    another: Option<Made>,
    data: Option<serde_json::Value>,
    year: Option<i64>,
}

impl Moments {
    /// The moment the scenario gave, as a count of milliseconds.
    ///
    /// # Panics
    ///
    /// Where no moment was given.
    fn count(&self) -> i64 {
        self.count.expect("no moment was given")
    }

    /// The other read-only date the scenario made.
    ///
    /// # Panics
    ///
    /// Where no other read-only date was made, or it was refused.
    fn another_date(&self) -> ReadOnlyDate {
        date_of(
            self.another,
            "no other read-only date was made",
            "the other was refused",
        )
    }

    /// The read-only date the scenario made or read.
    ///
    /// # Panics
    ///
    /// Where no read-only date was made or read, or it was refused.
    fn date(&self) -> ReadOnlyDate {
        date_of(self.made, "no read-only date was made", "it was refused")
    }
}

/// The read-only date `made`, where one was made and not refused.
///
/// # Panics
///
/// Where nothing was made, saying `unmade`, or it was refused, saying `refused` and the rule it
/// broke.
#[track_caller]
fn date_of(made: Option<Made>, unmade: &str, refused: &str) -> ReadOnlyDate {
    match made.expect(unmade) {
        Ok(date) => date,
        Err(refusal) => panic!("{refused} for breaking {}", refusal.code()),
    }
}

#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Moments, count: i64) {
    world.count = Some(count);
}

/// Makes a read-only date from the moment given.
///
/// # Panics
///
/// Where no moment was given.
#[given("a read-only date made from it")]
#[when("a read-only date is made from it")]
fn a_read_only_date_is_made_from_it(world: &mut Moments) {
    world.made = Some(ReadOnlyDate::from_millis(world.count()));
}

#[given(expr = "another moment {int} milliseconds after the start of 1970")]
fn another_moment(world: &mut Moments, count: i64) {
    world.other_count = Some(count);
}

// Made from the other moment where there is one, and from the same moment where
// there is not: two read-only dates of one moment are what the scenario is about.
/// Makes another read-only date, from the other moment or the same one.
///
/// # Panics
///
/// Where neither another moment nor a moment was given.
#[given("another read-only date made from it")]
fn another_read_only_date_made_from_it(world: &mut Moments) {
    let count = world.other_count.unwrap_or_else(|| world.count());
    world.another = Some(ReadOnlyDate::from_millis(count));
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a read-only date is read from {string}")]
fn a_read_only_date_is_read_from(world: &mut Moments, written: String) {
    world.made = Some(ReadOnlyDate::from_str(&written));
}

/// Checks the moment the read-only date is.
///
/// # Panics
///
/// Where no read-only date was made or read, or it was refused, or it is not the moment `count`.
#[then(expr = "the read-only date is the moment {int} milliseconds after the start of 1970")]
fn the_read_only_date_is_the_moment(world: &mut Moments, count: i64) {
    assert_eq!(world.date().to_millis(), count);
}

/// Writes the read-only date down as data.
///
/// # Panics
///
/// Where no read-only date was made or read, or it was refused.
#[when("the read-only date is written down as data")]
fn the_read_only_date_is_written_down_as_data(world: &mut Moments) {
    let written = serde_json::to_value(world.date()).expect("a moment can be written as data");
    world.data = Some(written);
}

/// Checks what the read-only date says, written in UTC.
///
/// # Panics
///
/// Where no read-only date was made or read, or it was refused, or it does not say `written`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the read-only date says {string}")]
fn the_read_only_date_says(world: &mut Moments, written: String) {
    assert_eq!(world.date().to_iso_string(), written);
}

/// Finds the year the read-only date falls in.
///
/// # Panics
///
/// Where no read-only date was made or read, or it was refused.
#[when("the year of the read-only date is found")]
fn the_year_of_the_read_only_date_is_found(world: &mut Moments) {
    let year = world.date().utc_year();
    world.year = Some(year);
}

/// Checks the year found.
///
/// # Panics
///
/// Where no year was found, or it is not `year`.
#[then(expr = "the year is {int}")]
fn the_year_is(world: &mut Moments, year: i64) {
    assert_eq!(world.year, Some(year));
}

/// Checks that the read-only date was refused, and for breaking which rule.
///
/// # Panics
///
/// Where no read-only date was made or read, or one was made, or it was refused for breaking
/// another rule than `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Moments, code: String) {
    match world.made.expect("no read-only date was made") {
        Ok(date) => panic!("a read-only date was made, {date:?}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

/// Checks what the read-only date was written down as.
///
/// # Panics
///
/// Where nothing was written as data, or it is not the text `written`.
#[then(expr = "what was written as data is {string}")]
fn what_was_written_as_data_is(world: &mut Moments, written: String) {
    let data = world.data.as_ref().expect("nothing was written as data");
    assert_eq!(data, &serde_json::Value::String(written));
}

/// Checks that the two read-only dates are the same.
///
/// # Panics
///
/// Where either read-only date was not made or was refused, or they differ.
#[then("the two read-only dates are the same")]
fn the_two_read_only_dates_are_the_same(world: &mut Moments) {
    assert_eq!(world.date(), world.another_date());
}

/// Checks that the two read-only dates differ.
///
/// # Panics
///
/// Where either read-only date was not made or was refused, or they are the same.
#[then("the two read-only dates differ")]
fn the_two_read_only_dates_differ(world: &mut Moments) {
    assert_ne!(world.date(), world.another_date());
}

/// Checks that the first read-only date is before the other.
///
/// # Panics
///
/// Where either read-only date was not made or was refused, or the first is not before the other.
#[then("the first read-only date is before the other")]
fn the_first_read_only_date_is_before_the_other(world: &mut Moments) {
    assert!(world.date() < world.another_date());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Moments::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/read_only_date.feature"
    )));
}
