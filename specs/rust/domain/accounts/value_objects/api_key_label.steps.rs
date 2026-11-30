// The steps of api_key_label.feature, carried out against
// rust/crates/domain/src/accounts/value_objects/api_key_label.rs. Not a harness of
// cargo's: cucumber reads the feature and calls these, and there are no tests besides
// (AI.md section 1).
use croquetscores_domain::accounts::value_objects::api_key_label::{ApiKeyLabel, ApiKeyLabelCode};
use croquetscores_domain::common::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<ApiKeyLabel, ValidationError<ApiKeyLabelCode>>;

#[derive(Debug, Default, World)]
struct Labels {
    made: Option<Made>,
}

impl Labels {
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no api key label was made")
    }
}

#[when(expr = "the api key label {string} is made")]
fn the_api_key_label_is_made(world: &mut Labels, written: String) {
    world.made = Some(ApiKeyLabel::from(&unescape(&written)));
}

#[when(expr = "an api key label of {int} characters is made")]
fn an_api_key_label_of_characters_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::from(&"a".repeat(length)));
}

#[when(
    expr = "an api key label of {int} accented letters is made with each accent typed after its letter"
)]
fn an_api_key_label_of_accented_letters_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::from(&"e\u{301}".repeat(length)));
}

#[when(expr = "an api key label of {int} characters with spaces around it is made")]
fn an_api_key_label_with_spaces_around_it_is_made(world: &mut Labels, length: usize) {
    world.made = Some(ApiKeyLabel::from(&format!("  {}  ", "a".repeat(length))));
}

#[then(expr = "the api key label is written {string}")]
fn the_api_key_label_is_written(world: &mut Labels, written: String) {
    match world.made() {
        Ok(label) => assert_eq!(label.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Labels) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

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
