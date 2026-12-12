//! The steps of `refused.feature`, carried out against `rust/crates/domain/src/refused.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1). The TypeScript feature's two scenarios about naming a refusal after its
//! kind are not here: a refusal is one type in Rust, so there is no kind to name it after.
#![warn(clippy::pedantic)]
use std::error::Error;
use std::fmt;

use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

/// The failure a refusal is caused by, as the store's would be.
#[derive(Debug)]
struct StoreFailed;

impl fmt::Display for StoreFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the store failed")
    }
}

impl Error for StoreFailed {}

/// The message the scenario gave, whether the store failed, and the refusal made of them.
#[derive(Debug, Default, World)]
struct Refusals {
    message: Option<String>,
    store_failed: bool,
    refusal: Option<Refused>,
}

impl Refusals {
    /// The refusal the scenario made.
    ///
    /// # Panics
    ///
    /// Where nothing was refused.
    fn refusal(&self) -> &Refused {
        self.refusal.as_ref().expect("nothing was refused")
    }
}

#[given(expr = "the message {string}")]
fn the_message(world: &mut Refusals, message: String) {
    world.message = Some(message);
}

#[given("the store failed")]
fn the_store_failed(world: &mut Refusals) {
    world.store_failed = true;
}

/// Refuses the example with the code `code` and the message given.
///
/// # Panics
///
/// Where no message was given, or `code` is not the example's, as `example_code` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the example is refused with {string}")]
fn refused(world: &mut Refusals, code: String) {
    let message = world.message.as_deref().expect("no message was given");
    world.refusal = Some(Refused::new(example_code(&code), message));
}

/// Refuses the example with the code `code` and the message given, because the store failed.
///
/// # Panics
///
/// Where the store did not fail, or no message was given, or `code` is not the example's, as
/// `example_code` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the example is refused with {string} because of it")]
fn refused_because_of_it(world: &mut Refusals, code: String) {
    assert!(world.store_failed, "nothing failed");
    let message = world.message.as_deref().expect("no message was given");
    world.refusal = Some(Refused::because(example_code(&code), message, StoreFailed));
}

/// Checks the refusal's code.
///
/// # Panics
///
/// Where nothing was refused, or the code is not `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal's code is {string}")]
fn the_code_is(world: &mut Refusals, code: String) {
    assert_eq!(world.refusal().code(), code);
}

/// Checks the refusal's message.
///
/// # Panics
///
/// Where nothing was refused, or the message is not `message`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal's message is {string}")]
fn the_message_is(world: &mut Refusals, message: String) {
    assert_eq!(world.refusal().message(), message);
}

/// Checks that the refusal was caused by the store's failure.
///
/// # Panics
///
/// Where nothing was refused, or the refusal has no cause, or its cause is something else.
#[then("the refusal's cause is the store's failure")]
fn the_cause_is_the_store_failure(world: &mut Refusals) {
    let cause = world.refusal().source().expect("the refusal has no cause");
    assert!(
        cause.downcast_ref::<StoreFailed>().is_some(),
        "the cause is {cause}"
    );
}

/// Checks that the refusal has no cause.
///
/// # Panics
///
/// Where nothing was refused, or the refusal has a cause.
#[then("the refusal has no cause")]
fn the_refusal_has_no_cause(world: &mut Refusals) {
    assert!(world.refusal().source().is_none());
}

/// The code the feature wrote as `code`, as one a refusal can be given. A refusal's code is a
/// `&'static str`, so a step names the codes it may be given rather than taking them from the
/// feature's text. The feature gives only the example's.
///
/// # Panics
///
/// Where `code` is not the example's, `Example.Refused`.
fn example_code(code: &str) -> &'static str {
    match code {
        "Example.Refused" => "Example.Refused",
        other => panic!("the example refusal is not given the code {other}"),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Refusals::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/refused.feature"
    )));
}
