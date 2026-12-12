//! The steps of `handicap_shown.feature`, carried out against
//! `rust/crates/web/src/handicap_shown.rs`. Not a harness of cargo's: cucumber reads the feature
//! and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_web::handicap_shown::handicap_shown;
use cucumber::{World, given, then, when};

/// The handicap a scenario wrote, and what is shown for it.
#[derive(Debug, Default, World)]
struct Handicaps {
    written: Option<String>,
    shown: Option<String>,
}

#[given(expr = "the handicap {string}")]
fn the_handicap(world: &mut Handicaps, written: String) {
    world.written = Some(written);
}

/// Shows the handicap the scenario gave.
///
/// # Panics
///
/// Where the scenario gave no handicap.
#[when(expr = "the handicap is shown")]
fn the_handicap_is_shown(world: &mut Handicaps) {
    let written = world.written.as_ref().expect("No handicap was given.");
    world.shown = Some(handicap_shown(written).to_owned());
}

/// Checks what is shown for the handicap.
///
/// # Panics
///
/// Where what is shown is not `shown`, or the handicap has not been shown.
#[then(expr = "the handicap shown is {string}")]
fn the_handicap_shown_is(world: &mut Handicaps, shown: String) {
    assert_eq!(world.shown, Some(shown));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Handicaps::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/handicap_shown.feature"
            )),
    );
}
