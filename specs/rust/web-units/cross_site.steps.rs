// The steps of cross_site.feature, carried out against rust/crates/web/src/cross_site.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_web::cross_site::{Provenance, is_refused};
use cucumber::{World, given, then};

#[derive(Debug, Default, World)]
struct Requests {
    described: Option<Provenance>,
}

impl Requests {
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

#[given(expr = "it is not addressed to anywhere")]
fn it_is_not_addressed_to_anywhere(world: &mut Requests) {
    world.described().host = None;
}

#[given(expr = "the browser does not say where it came from")]
fn the_browser_does_not_say_where_it_came_from(world: &mut Requests) {
    world.described().sec_fetch_site = None;
}

#[given(expr = "its origin is {string}")]
fn its_origin_is(world: &mut Requests, origin: String) {
    world.described().origin = Some(origin);
}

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
