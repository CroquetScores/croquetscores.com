//! The steps of `moments.feature`, carried out against `src/crates/application/src/moments.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_application::moments::{A_DAY, AN_HOUR, moment_written, shifted_by};
use croquetscores_domain::read_only_date::{ReadOnlyDate, ReadOnlyDateError};
use cucumber::{World, given, then, when};

/// The world of `moments.feature`: the moment the scenario gave, and what came of reading or
/// moving one.
#[derive(Debug, Default, World)]
struct Moments {
    given: Option<ReadOnlyDate>,
    made: Option<Result<ReadOnlyDate, ReadOnlyDateError>>,
}

impl Moments {
    /// The moment the scenario gave.
    ///
    /// # Panics
    ///
    /// Where the scenario gave none.
    fn given(&self) -> ReadOnlyDate {
        self.given.expect("No moment was given.")
    }

    /// What came of reading or moving a moment.
    ///
    /// # Panics
    ///
    /// Where no moment was read or moved.
    fn made(&self) -> Result<ReadOnlyDate, ReadOnlyDateError> {
        self.made.expect("No moment was read or moved.")
    }
}

/// Gives the moment `written`, in the one form a moment is kept in.
///
/// # Panics
///
/// Where `written` is not in that form.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Moments, written: String) {
    world.given = Some(ReadOnlyDate::from_str(&written).expect("a moment"));
}

/// Reads `written` as a request writes a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the moment written {string} is read")]
fn the_moment_written_is_read(world: &mut Moments, written: String) {
    world.made = Some(moment_written(&written));
}

/// Moves the moment given by `hours` hours.
///
/// # Panics
///
/// Where no moment was given.
#[when(regex = r"^it is moved by (-?\d+) hours?$")]
fn moved_by_hours(world: &mut Moments, hours: i64) {
    world.made = Some(Ok(shifted_by(world.given(), hours * AN_HOUR)));
}

/// Moves the moment given by `days` days.
///
/// # Panics
///
/// Where no moment was given.
#[when(regex = r"^it is moved by (-?\d+) days?$")]
fn moved_by_days(world: &mut Moments, days: i64) {
    world.made = Some(Ok(shifted_by(world.given(), days * A_DAY)));
}

/// Checks the moment read or moved to is `written`.
///
/// # Panics
///
/// Where none was read or moved to, it was refused, or it is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is the moment {string}")]
fn it_is_the_moment(world: &mut Moments, written: String) {
    let made = world.made().expect("The moment was refused.");
    assert_eq!(made.to_iso_string(), written);
}

/// Checks the moment written was refused as unreadable.
///
/// # Panics
///
/// Where it was read.
#[then("it is refused as unreadable")]
fn refused_as_unreadable(world: &mut Moments) {
    assert_eq!(world.made(), Err(ReadOnlyDateError::Unreadable));
}

/// What the runner carries out of these steps: `moments.feature`.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::of::<Moments>("specs/application/moments.feature")
}
