//! The steps of `without_html.feature`, carried out against
//! `rust/crates/domain/src/text/without_html.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::text::without_html_or_scripts;
use cucumber::gherkin::Step;
use cucumber::{World, then, when};

#[path = "../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[path = "../support/doc_string_as_written.rs"]
mod doc_string_as_written;
use doc_string_as_written::as_written;

/// The text the scenario had its HTML taken out of, as it was left.
#[derive(Debug, Default, World)]
struct Texts {
    cleaned: Option<String>,
}

impl Texts {
    /// The text that had its HTML taken out.
    ///
    /// # Panics
    ///
    /// Where no text has had its HTML taken out.
    fn cleaned(&self) -> &str {
        self.cleaned.as_deref().expect("no text was cleaned")
    }
}

/// Takes the HTML out of the text the scenario wrote as `written`.
///
/// # Panics
///
/// Where `written` cannot be read, as `unescape` says, or the domain panics on cleaning it, which
/// `without_html_or_scripts` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the text {string} has its HTML taken out")]
fn the_text_has_its_html_taken_out(world: &mut Texts, written: String) {
    world.cleaned = Some(without_html_or_scripts(&unescape(&written)));
}

/// Takes the HTML out of the text written in the step's doc string.
///
/// # Panics
///
/// Where the step has no doc string, or the domain panics on cleaning it, which
/// `without_html_or_scripts` says never happens in practice.
#[when("the text has its HTML taken out:")]
fn the_text_has_its_html_taken_out_from(world: &mut Texts, step: &Step) {
    world.cleaned = Some(without_html_or_scripts(&as_written(step)));
}

/// Checks the text left once its HTML was taken out.
///
/// # Panics
///
/// Where no text has had its HTML taken out, or what is left is not `written`, or `written`
/// cannot be read, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the text is {string}")]
fn the_text_is(world: &mut Texts, written: String) {
    assert_eq!(world.cleaned(), unescape(&written));
}

/// Checks the text left once its HTML was taken out against the step's doc string.
///
/// # Panics
///
/// Where no text has had its HTML taken out, or the step has no doc string, or what is left is
/// not what the doc string says.
#[then("the text reads:")]
fn the_text_reads(world: &mut Texts, step: &Step) {
    assert_eq!(world.cleaned(), as_written(step));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Texts::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/text/without_html.feature"
    )));
}
