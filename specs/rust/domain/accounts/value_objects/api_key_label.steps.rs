//! The steps of `api_key_label.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/api_key_label.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::accounts::value_objects::api_key_label::{ApiKeyLabel, ApiKeyLabelCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<ApiKeyLabel, ValidationError<ApiKeyLabelCode>>;

/// The label the scenario made, or why making it was refused.
#[derive(Debug, Default, World)]
struct Labels {
    made: Option<Made>,
}

impl Labels {
    /// The label the scenario made, or why making it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario made no label.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no api key label was made")
    }

    /// The label the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no label, or making it was refused.
    fn label(&self) -> &ApiKeyLabel {
        match self.made() {
            Ok(label) => label,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// Makes a key's label of `written`.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the api key label {string} is made")]
fn the_api_key_label_is_made(world: &mut Labels, written: String) {
    world.made = Some(ApiKeyLabel::new(&unescape(&written)));
}

#[when(expr = "an api key label of {int} characters is made")]
fn an_api_key_label_of_characters_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::new(&"a".repeat(length)));
}

#[when(
    expr = "an api key label of {int} accented letters is made with each accent typed after its letter"
)]
fn an_api_key_label_of_accented_letters_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::new(&"e\u{301}".repeat(length)));
}

#[when(expr = "an api key label of {int} characters with spaces around it is made")]
fn an_api_key_label_with_spaces_around_it_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::new(&format!("  {}  ", "a".repeat(length))));
}

/// Checks that the label made is written `written`.
///
/// # Panics
///
/// Where no label was made, or making it was refused, or it is written otherwise, or `written` has
/// a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the api key label is written {string}")]
fn the_api_key_label_is_written(world: &mut Labels, written: String) {
    assert_eq!(world.label().as_str(), unescape(&written));
}

/// Checks that making the label was not refused.
///
/// # Panics
///
/// Where no label was made, or making it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Labels) {
    let _ = world.label();
}

/// Checks that making the label was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no label was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Labels, code: String) {
    match world.made() {
        Ok(label) => panic!("it was made, as {label}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Labels::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/value_objects/api_key_label.feature"
    )));
}
