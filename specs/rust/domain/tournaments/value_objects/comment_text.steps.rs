//! The steps of `comment_text.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/comment_text.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::comment_text::{
    CommentText, CommentTextCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for, expect_made};

type Made = Result<CommentText, ValidationError<CommentTextCode>>;

/// The comment the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct Texts {
    made: Option<Made>,
}

impl Texts {
    /// The comment the scenario made, or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no comment was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no comment was made")
    }
}

/// Makes the comment `written`.
///
/// # Panics
///
/// Where `written` has a backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is made")]
fn the_comment_text_is_made(world: &mut Texts, written: String) {
    world.made = Some(CommentText::new(&unescape(&written)));
}

#[when(expr = "a comment of {int} characters is made")]
fn a_comment_text_of_characters_is_made(world: &mut Texts, length: usize) {
    world.made = Some(CommentText::new(&"a".repeat(length)));
}

/// Each accented letter written as the letter and then its accent, which is how
/// some keyboards type it.
#[when(
    expr = "a comment of {int} accented letters is made with each accent typed after its letter"
)]
fn a_comment_text_of_accented_letters_is_made(world: &mut Texts, length: usize) {
    world.made = Some(CommentText::new(&"e\u{301}".repeat(length)));
}

/// Checks that the comment is written `written`.
///
/// # Panics
///
/// Where no comment was made, or it was refused, or it is written otherwise, or `written` has a
/// backslash the scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the comment is written {string}")]
fn the_comment_text_is_written(world: &mut Texts, written: String) {
    assert_eq!(expect_made(world.made()).as_str(), unescape(&written));
}

/// Checks that the comment was made.
///
/// # Panics
///
/// Where no comment was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Texts) {
    expect_made(world.made());
}

/// Checks that making the comment was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no comment was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Texts, code: String) {
    assert_refused_for(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Texts::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/comment_text.feature"
    )));
}
