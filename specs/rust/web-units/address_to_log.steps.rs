//! The steps of `address_to_log.feature`, carried out against
//! `rust/crates/web/src/address_to_log.rs`. Not a harness of cargo's: cucumber reads the feature
//! and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_web::address_to_log::address_to_log;
use cucumber::{World, given, then, when};

/// The address a scenario requested, and what the log was given for it.
#[derive(Debug, Default, World)]
struct Addresses {
    requested: Option<String>,
    logged: Option<String>,
}

#[given(expr = "the requested address {string}")]
fn the_requested_address(world: &mut Addresses, address: String) {
    world.requested = Some(address);
}

/// Writes the requested address as the log would.
///
/// # Panics
///
/// Where the scenario requested no address.
#[when(expr = "the address is written for the log")]
fn the_address_is_written_for_the_log(world: &mut Addresses) {
    let requested = world.requested.as_ref().expect("No address was requested.");
    world.logged = Some(address_to_log(requested));
}

/// Checks that the log was given `expected` for the requested address.
///
/// # Panics
///
/// Where the address logged is not `expected`, or no address has been written for the log.
#[then(expr = "the address is logged as {string}")]
fn the_address_is_logged_as(world: &mut Addresses, expected: String) {
    assert_eq!(world.logged, Some(expected));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Addresses::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/address_to_log.feature"
            )),
    );
}
