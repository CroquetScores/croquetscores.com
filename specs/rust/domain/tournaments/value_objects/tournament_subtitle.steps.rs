//! The steps of `tournament_subtitle.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_subtitle.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::{
    TournamentSubtitle, TournamentSubtitleCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../../support/doc_string_as_written.rs"]
mod doc_string_as_written;
use doc_string_as_written::as_written;

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_unshown, expect_made};

type Made = Result<Option<TournamentSubtitle>, ValidationError<TournamentSubtitleCode>>;

/// What the scenario has said the subtitle is to be, and the subtitle made, if any, or why it was
/// refused.
#[derive(Debug, Default, World)]
struct Subtitles {
    /// What the subtitle is to be, built up by the scenario.
    text: String,
    made: Option<Made>,
}

impl Subtitles {
    /// What became of the subtitle the scenario made.
    ///
    /// # Panics
    ///
    /// Where no subtitle was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no subtitle was made")
    }

    /// The subtitle the scenario made, or nothing where what it made was no subtitle.
    ///
    /// # Panics
    ///
    /// Where no subtitle was made, or it was refused.
    fn subtitle(&self) -> Option<&TournamentSubtitle> {
        expect_made(self.made()).as_ref()
    }
}

/// Makes the subtitle `written`.
///
/// # Panics
///
/// Where `written` has something escaped in it that a scenario cannot write, as `unescape` says, or
/// the domain panics on making it, which `TournamentSubtitle::new` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the subtitle {string} is made")]
fn the_subtitle_is_made(world: &mut Subtitles, written: String) {
    world.made = Some(TournamentSubtitle::new(&unescape(&written)));
}

/// Makes the subtitle the step's doc string says.
///
/// # Panics
///
/// Where the step has no doc string, or the domain panics on making it, which
/// `TournamentSubtitle::new` says never happens in practice.
#[when("the subtitle is made from:")]
fn the_subtitle_is_made_from(world: &mut Subtitles, step: &Step) {
    world.made = Some(TournamentSubtitle::new(&as_written(step)));
}

/// Begins what the subtitle is to be with `length` characters. What the scenario says of the
/// subtitle is kept until it says to make it.
#[given(expr = "a subtitle of {int} characters")]
fn a_subtitle_of_characters(world: &mut Subtitles, length: usize) {
    world.text = "a".repeat(length);
}

#[given(expr = "a subtitle of {int} letters, each with an accent")]
fn a_subtitle_of_letters_each_with_an_accent(world: &mut Subtitles, length: usize) {
    world.text = "\u{e9}".repeat(length);
}

/// Each accented letter written as the letter and then its accent, which is how some keyboards type
/// it.
#[given("each accent is typed after its letter")]
fn each_accent_is_typed_after_its_letter(world: &mut Subtitles) {
    world.text = world.text.nfd().collect();
}

#[given("it has spaces around it")]
fn it_has_spaces_around_it(world: &mut Subtitles) {
    world.text = format!("  {}  ", world.text);
}

/// Adds `then` to the end of what the subtitle is to be.
///
/// # Panics
///
/// Where `then` has something escaped in it that a scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} follows it")]
fn follows_it(world: &mut Subtitles, then: String) {
    world.text.push_str(&unescape(&then));
}

/// Makes the subtitle the scenario has said.
///
/// # Panics
///
/// Where the domain panics on making it, which `TournamentSubtitle::new` says never happens in
/// practice.
#[when("the subtitle is made")]
fn the_subtitle_is_made_as_said(world: &mut Subtitles) {
    world.made = Some(TournamentSubtitle::new(&world.text));
}

/// Checks the subtitle made.
///
/// # Panics
///
/// Where the subtitle is not `written`, or there is no subtitle, or no subtitle was made, or it was
/// refused; or where `written` has something escaped in it that a scenario cannot write, as
/// `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subtitle is {string}")]
fn the_subtitle_is(world: &mut Subtitles, written: String) {
    let subtitle = world.subtitle().expect("there is no subtitle");
    assert_eq!(subtitle.markdown(), unescape(&written));
}

/// Checks the subtitle made against the step's doc string.
///
/// # Panics
///
/// Where the subtitle is not what the doc string says, or the step has no doc string, or there is
/// no subtitle, or no subtitle was made, or it was refused.
#[then("the subtitle reads:")]
fn the_subtitle_reads(world: &mut Subtitles, step: &Step) {
    let subtitle = world.subtitle().expect("there is no subtitle");
    assert_eq!(subtitle.markdown(), as_written(step));
}

/// Checks that what was made was no subtitle.
///
/// # Panics
///
/// Where a subtitle was made, or nothing was made, or it was refused.
#[then("there is no subtitle")]
fn there_is_no_subtitle(world: &mut Subtitles) {
    assert!(world.subtitle().is_none());
}

/// Checks that the subtitle was not refused.
///
/// # Panics
///
/// Where nothing was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Subtitles) {
    expect_made(world.made());
}

/// Checks that the subtitle was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was made, it was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Subtitles, code: String) {
    assert_refused_for_unshown(world.made(), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Subtitles::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/tournament_subtitle.feature"
            )),
    );
}
