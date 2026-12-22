//! The steps of `cross_site.feature`, carried out against `src/crates/web/src/requests/cross_site.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use croquetscores_web::requests::cross_site::{Provenance, is_refused};
use cucumber::{World, given, then};

/// Where a request is sent when a scenario does not say: an address that is not the site's own
/// API, so that only a change is judged, as the running site's steps do.
const NOWHERE: &str = "/api/nothing-is-here";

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
        path: NOWHERE.to_owned(),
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

/// Sends the request to `path`.
///
/// # Panics
///
/// As `described` does: where the scenario has described no request.
#[given(expr = "it asks for the path {string}")]
fn it_asks_for_the_path(world: &mut Requests, path: String) {
    world.described().path = path;
}

/// Says the browser said in Sec-Fetch-Site that the request came from `from`.
///
/// # Panics
///
/// As `described` does: where the scenario has described no request.
#[given(expr = "the browser says it came from {string}")]
fn the_browser_says_it_came_from(world: &mut Requests, from: String) {
    world.described().sec_fetch_site = Some(from);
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

/// Checks that the site lets the request through.
///
/// # Panics
///
/// Where the request is refused, or the scenario has described no request.
#[then(expr = "it is let through")]
fn it_is_let_through(world: &mut Requests) {
    assert!(!is_refused(world.described()));
}

/// What the runner carries out of these steps: `cross_site.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Requests>("specs/web-units/requests/cross_site.feature")
}
