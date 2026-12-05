// The steps of security_headers.feature, carried out against
// rust/crates/web/src/security_headers.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_SECURITY_POLICY, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderMap, Request};
use axum::response::IntoResponse;
use axum::routing::get;
use croquetscores_web::security_headers::register_security_headers;
use cucumber::{World, then, when};
use tower::ServiceExt;

#[derive(Debug, Default, World)]
struct Answers {
    headers: Option<HeaderMap>,
}

// A router with the one thing under test and the route the scenario asks for, rather than the
// whole site: the headers do not depend on what a route holds, and a site with a database would
// answer the same slower. It is asked in process, so no socket is opened.
async fn asked(world: &mut Answers, address: &str) {
    let router = register_security_headers(Router::new().route(
        "/its-own",
        get(|| async {
            (
                [(CONTENT_SECURITY_POLICY, "default-src 'none'")],
                axum::response::Html("<p>a page with a policy of its own</p>"),
            )
                .into_response()
        }),
    ));
    let request = Request::get(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    let answer = router
        .oneshot(request)
        .await
        .expect("A router does not fail to answer.");
    world.headers = Some(answer.headers().clone());
}

fn header<'a>(world: &'a Answers, name: &axum::http::HeaderName) -> &'a str {
    let headers = world.headers.as_ref().expect("Nothing has been asked for.");
    headers
        .get(name)
        .unwrap_or_else(|| panic!("The answer has no {name} header."))
        .to_str()
        .expect("The header is not text.")
}

#[when(expr = "a reader asks for a page that sets its own policy")]
async fn a_reader_asks_for_a_page_that_sets_its_own_policy(world: &mut Answers) {
    asked(world, "/its-own").await;
}

#[then(expr = "its policy is the page's own")]
fn its_policy_is_the_pages_own(world: &mut Answers) {
    assert_eq!(
        header(world, &CONTENT_SECURITY_POLICY),
        "default-src 'none'"
    );
}

#[then(expr = "it asks that its kind is not guessed")]
fn it_asks_that_its_kind_is_not_guessed(world: &mut Answers) {
    assert_eq!(header(world, &X_CONTENT_TYPE_OPTIONS), "nosniff");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Answers::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/security_headers.feature"
    )));
}
