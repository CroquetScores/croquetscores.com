//! The steps of `trim.feature`, carried out against `rust/crates/domain/src/text/trim.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::text::trim;
use cucumber::{World, then, when};

#[path = "../support/unescape.rs"]
mod unescape;
use unescape::unescape;

/// The 25 characters the old site's language takes off an end: what it calls white space and what
/// it calls a line terminator. Found by asking its runtime of every character there is, which is
/// what makes this the old site's and not Rust's.
const TAKEN_OFF: [u32; 25] = [
    0x0009, 0x000a, 0x000b, 0x000c, 0x000d, 0x0020, 0x00a0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003,
    0x2004, 0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000,
    0xfeff,
];

/// What was left of the text the scenario trimmed.
#[derive(Debug, Default, World)]
struct Trimming {
    left: Option<String>,
}

/// Trims the text the scenario wrote as `written`.
///
/// # Panics
///
/// Where `written` cannot be read, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "{string} is trimmed")]
fn is_trimmed(world: &mut Trimming, written: String) {
    world.left = Some(trim(&unescape(&written)).to_owned());
}

/// Checks what was left of the text trimmed.
///
/// # Panics
///
/// Where nothing was trimmed, or what is left is not `written`, or `written` cannot be read, as
/// `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what is left is {string}")]
fn what_is_left_is(world: &mut Trimming, written: String) {
    assert_eq!(world.left.as_deref(), Some(unescape(&written).as_str()));
}

/// Checks that, of every character there is, exactly the 25 the old site takes off are taken off.
///
/// # Panics
///
/// Where the characters taken off are not those in `TAKEN_OFF`.
#[then("of every character, exactly the 25 the old site takes off are taken off")]
fn of_every_character_exactly_the_25_are_taken_off(_world: &mut Trimming) {
    let mut taken_off = Vec::new();
    for code in 0..=0x0010_ffff_u32 {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        // Alone, it is nothing once it is trimmed if it is one that is taken off.
        let alone = character.to_string();
        if trim(&alone).is_empty() {
            taken_off.push(code);
        }
    }
    assert_eq!(
        taken_off, TAKEN_OFF,
        "the characters taken off are not the old site's"
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Trimming::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/text/trim.feature"
    )));
}
