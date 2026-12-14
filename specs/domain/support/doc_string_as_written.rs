//! A step's doc string as it was written, for steps that check text whose lines and spaces are what
//! the scenario is about. Included by the steps of a tournament's subtitle and of taking HTML out
//! of text.
use cucumber::gherkin::Step;

/// The lines of `step`'s doc string as they were written: the indent they are set under taken off,
/// and nothing else of them.
///
/// # Panics
///
/// Where the step has no doc string.
pub fn as_written(step: &Step) -> String {
    let written = step.docstring.as_deref().expect("a doc string");
    let written = written.strip_prefix('\n').unwrap_or(written);
    written.strip_suffix('\n').unwrap_or(written).to_owned()
}
