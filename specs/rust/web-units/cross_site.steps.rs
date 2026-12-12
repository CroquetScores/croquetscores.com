//! The steps of `cross_site.feature`, carried out against `rust/crates/web/src/cross_site.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_web::cross_site::{Provenance, is_refused};
use cucumber::{World, given, then};

/// The request a scenario describes, by where it says it came from and where it is addressed.
#[derive(Debug, Default, World)]
struct Requests {
    described: Option<Provenance>,
}

impl Requests {
    /// The request the scenario described, to say more of it.
    ///
    /// # Panics
    ///
    /// Where the scenario has described no request.
    fn described(&mut self) -> &mut Provenance {
        self.described
            .as_mut()
            .expect("No request has been described.")
    }
}

#[given(expr = "a {word} request addressed to {string}")]
fn a_request_addressed_to(world: &mut Requests, method: String, host: String) {
    world.described = Some(Provenance {
        method,
        sec_fetch_site: None,
        origin: None,
        host: Some(host),
    });
}

/// Says the request is addressed to no host.
///
/// # Panics
///
/// As `described` does: where the scenario has described no request.
#[given(expr = "it is not addressed to anywhere")]
fn it_is_not_addressed_to_anywhere(world: &mut Requests) {
    world.described().host = None;
}

/// Says the browser sent no word of which site the request came from.
///
/// # Panics
///
/// As `described` does: where the scenario has described no request.
#[given(expr = "the browser does not say where it came from")]
fn the_browser_does_not_say_where_it_came_from(world: &mut Requests) {
    world.described().sec_fetch_site = None;
}

/// Gives the request the origin `origin`.
///
/// # Panics
///
/// As `described` does: where the scenario has described no request.
#[given(expr = "its origin is {string}")]
fn its_origin_is(world: &mut Requests, origin: String) {
    world.described().origin = Some(origin);
}

/// Checks that the site refuses the request as one from another site.
///
/// # Panics
///
/// Where the request is not refused, or the scenario has described no request.
#[then(expr = "it is refused")]
fn it_is_refused(world: &mut Requests) {
    assert!(is_refused(world.described()));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Requests::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/cross_site.feature"
    )));
}
