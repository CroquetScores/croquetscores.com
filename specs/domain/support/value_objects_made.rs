//! What became of a value object a scenario made: the value, or the rule the domain refused it for
//! breaking. Every value object refused with a `ValidationError` is checked the same way, so it is
//! said here once. Included by the steps of the tournaments' value objects.
use std::fmt::{Debug, Display};

use croquetscores_domain::validation::{Code, ValidationError};

/// What was made, where it was not refused.
///
/// # Panics
///
/// Where it was refused, saying for breaking which rule.
#[track_caller]
pub fn expect_made<T, C: Code>(made: &Result<T, ValidationError<C>>) -> &T {
    match made {
        Ok(value) => value,
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

/// Checks that what was made was refused for breaking the rule `code`, showing what was made as it
/// is written where it was not refused.
///
/// # Panics
///
/// Where it was made, or it was refused for breaking another rule.
#[track_caller]
pub fn assert_refused_for<T: Display, C: Code>(made: &Result<T, ValidationError<C>>, code: &str) {
    assert_refused(made, code, |value| format!("it was made, as {value}"));
}

/// Checks that what was made was refused for breaking the rule `code`, showing what was made as
/// `Debug` does where it was not refused, for a value that is not written as text.
///
/// # Panics
///
/// Where it was made, or it was refused for breaking another rule.
#[track_caller]
pub fn assert_refused_for_debug<T: Debug, C: Code>(
    made: &Result<T, ValidationError<C>>,
    code: &str,
) {
    assert_refused(made, code, |value| format!("it was made, as {value:?}"));
}

/// Checks that what was made was refused for breaking the rule `code`, saying only that it was made
/// where it was not refused.
///
/// # Panics
///
/// Where it was made, or it was refused for breaking another rule.
#[track_caller]
pub fn assert_refused_for_unshown<T, C: Code>(made: &Result<T, ValidationError<C>>, code: &str) {
    assert_refused(made, code, |_| "it was made".to_owned());
}

/// Checks that what was made was refused for breaking the rule `code`, saying what `was_made` says
/// where it was not refused.
///
/// # Panics
///
/// Where it was made, or it was refused for breaking another rule.
#[track_caller]
fn assert_refused<T, C: Code>(
    made: &Result<T, ValidationError<C>>,
    code: &str,
    was_made: impl FnOnce(&T) -> String,
) {
    match made {
        Ok(value) => panic!("{}", was_made(value)),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}
