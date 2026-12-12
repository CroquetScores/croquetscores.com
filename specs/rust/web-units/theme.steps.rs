//! The steps of `theme.feature`, carried out against `rust/crates/web/src/theme.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_web::theme::safe_return_path;
use cucumber::{World, then, when};

/// Where the reader is sent back to after choosing a theme, once a scenario has asked.
#[derive(Debug, Default, World)]
struct Returns {
    sent: Option<String>,
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a return to {string} is asked for")]
fn a_return_is_asked_for(world: &mut Returns, asked: String) {
    world.sent = Some(safe_return_path(Some(&asked)));
}

#[when(expr = "no return is asked for")]
fn no_return_is_asked_for(world: &mut Returns) {
    world.sent = Some(safe_return_path(None));
}

/// Checks that the reader is sent back to `sent`.
///
/// # Panics
///
/// Where the reader is not sent to `sent`, or the scenario asked for no return.
#[then(expr = "the reader is sent to {string}")]
fn the_reader_is_sent_to(world: &mut Returns, sent: String) {
    assert_eq!(world.sent, Some(sent));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Returns::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/theme.feature"
    )));
}
