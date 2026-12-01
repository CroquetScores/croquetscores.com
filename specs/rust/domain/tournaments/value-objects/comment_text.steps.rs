// The steps of comment_text.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/comment_text.rs. Not a harness of
// cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::comment_text::{
    CommentText, CommentTextCode,
};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<CommentText, ValidationError<CommentTextCode>>;

#[derive(Debug, Default, World)]
struct Texts {
    made: Option<Made>,
}

impl Texts {
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no comment was made")
    }
}

#[when(expr = "the comment {string} is made")]
fn the_comment_text_is_made(world: &mut Texts, written: String) {
    world.made = Some(CommentText::from(&unescape(&written)));
}

#[when(expr = "a comment of {int} characters is made")]
fn a_comment_text_of_characters_is_made(world: &mut Texts, length: usize) {
    world.made = Some(CommentText::from(&"a".repeat(length)));
}

// Each accented letter written as the letter and then its accent, which is how
// some keyboards type it.
#[when(
    expr = "a comment of {int} accented letters is made with each accent typed after its letter"
)]
fn a_comment_text_of_accented_letters_is_made(world: &mut Texts, length: usize) {
    world.made = Some(CommentText::from(&"e\u{301}".repeat(length)));
}

#[then(expr = "the comment is written {string}")]
fn the_comment_text_is_written(world: &mut Texts, written: String) {
    match world.made() {
        Ok(comment) => assert_eq!(comment.as_str(), unescape(&written)),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
    }
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Texts) {
    if let Err(refusal) = world.made() {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Texts, code: String) {
    match world.made() {
        Ok(comment) => panic!("it was made, as {comment}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Texts::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value-objects/comment_text.feature"
    )));
}
