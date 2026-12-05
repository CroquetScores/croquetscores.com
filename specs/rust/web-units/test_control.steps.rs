// The steps of test_control.feature, carried out against the site's test control
// (rust/crates/web/src/test_control.rs) on the application as the composition root builds it
// (rust/crates/web/src/server.rs), over Postgres. Not a harness of cargo's: cucumber reads the
// feature and calls these, and there are no tests besides (AI.md section 1).
//
// The site is asked in process, as a reader would ask it, so that no socket is opened.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// The files of the steps beneath are included under names those steps never use themselves,
// since the check that nothing beneath names the web tier (layers.feature) counts every module a
// runner of the web tier's has as the web tier's, wherever its file is.
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
// The server's clock, which the application's harness gives the application, under the name the
// harness knows it by. Nothing in this feature sets it.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use application::{Built, start_over};
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::CONTENT_LENGTH;
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use croquetscores_web::escape::escape;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::{World, given, then, when};

// The control's address for the time the site believes it is, which is what this feature asks.
const THE_CLOCK: &str = "/__test/clock";

// An address the site has nothing at, to hold what the control's refusal is like to.
const NOT_THERE: &str = "/there-is-no-page-here";

// More than any answer here could be.
const BODY_LIMIT: usize = 1024 * 1024;

// An answer, read whole, so that two can be held to each other.
#[derive(Debug, PartialEq, Eq)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

#[derive(Debug, Default, World)]
struct TestControlSite {
    built: Option<Built>,
    answer: Option<Answer>,
    // The address the answer was to.
    asked: Option<&'static str>,
    // Kept apart from `built`, since a site refused its token is never built, and these are all
    // a scenario of the refusal has of it.
    token: Option<String>,
    database_url: Option<String>,
    refusal: Option<String>,
}

impl TestControlSite {
    fn built(&mut self) -> &mut Built {
        self.built.as_mut().expect("The site was not started.")
    }

    fn answer(&self) -> &Answer {
        self.answer
            .as_ref()
            .expect("Nothing was asked of the site.")
    }

    async fn ask(&mut self, method: Method, path: &str, token: Option<&str>) -> Answer {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header(TEST_CONTROL_HEADER, token);
        }
        let response = self
            .built()
            .ask(request.body(Body::empty()).expect("a request"))
            .await;
        let (parts, body) = response.into_parts();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: to_bytes(body, BODY_LIMIT).await.expect("the answer's body"),
        }
    }
}

#[given("a site given no token")]
async fn a_site_given_no_token(world: &mut TestControlSite) {
    world.built = Some(Built::stand_up().await);
}

#[given(expr = "a site given the token {string}")]
async fn a_site_given_the_token(world: &mut TestControlSite, token: String) {
    world.built = Some(Built::stand_up_given_the_token(&token).await);
}

#[given(expr = "a token {string}")]
fn a_token(world: &mut TestControlSite, token: String) {
    world.token = Some(token);
}

// Named, and on a server nobody runs, since what the site is to refuse is the name, before it
// connects to anything. The name is written into the address as it is, so it has to be a plain
// one: a slash, a question mark or a hash in it would make the address name another database.
#[given(expr = "a database called {string}")]
fn a_database_called(world: &mut TestControlSite, name: String) {
    assert!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "A database called {name:?} cannot be written into an address as it is."
    );
    world.database_url = Some(format!("postgres://nobody@localhost:5432/{name}"));
}

#[when("the site is started over that database")]
fn the_site_is_started_over_that_database(world: &mut TestControlSite) {
    let database_url = world
        .database_url
        .as_deref()
        .expect("No database was called anything.");
    let token = world.token.as_deref().expect("No token was given.");
    world.refusal = start_over(database_url, token).err();
}

#[when(expr = "the clock is asked for with the token {string}")]
async fn the_clock_is_asked_for_with_the_token(world: &mut TestControlSite, token: String) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK);
}

#[when("the clock is asked for with no token")]
async fn the_clock_is_asked_for_with_no_token(world: &mut TestControlSite) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, None).await);
    world.asked = Some(THE_CLOCK);
}

// Answered as an address the site has nothing at is answered, the same in all it says, so that
// nothing in the answer tells whoever asked that the control is there. What the site answers for
// such an address is asked here, of the same site, as what the answer is held to.
//
// The page for an address that is not there says which address it was, as the address its forms
// for the theme and the language return to (errors.rs, layout.rs), so the one difference allowed
// is that: the address the scenario asked where the page names the one it was held to, and the
// length of the body that follows from it. Every other byte, every other header and the status are
// the same, or the answer is not that of a page that is not there.
#[then("the site answers that there is no such page")]
async fn the_site_answers_that_there_is_no_such_page(world: &mut TestControlSite) {
    let asked = world.asked.expect("Nothing was asked of the site.");
    let not_there = world.ask(Method::GET, NOT_THERE, None).await;
    assert_eq!(not_there.status, StatusCode::NOT_FOUND, "{not_there:?}");
    let page = String::from_utf8(not_there.body.to_vec()).expect("the page is text");
    assert!(
        page.contains(&escape(NOT_THERE)),
        "The page for {NOT_THERE} does not name it, so what it is held to has changed: {page}"
    );
    let body = Bytes::from(page.replace(&escape(NOT_THERE), &escape(asked)));
    let mut headers = not_there.headers;
    if headers.contains_key(CONTENT_LENGTH) {
        headers.insert(CONTENT_LENGTH, HeaderValue::from(body.len()));
    }
    let expected = Answer {
        status: not_there.status,
        headers,
        body,
    };
    assert_eq!(world.answer(), &expected);
}

#[then("the site answers that it is fine")]
async fn the_site_answers_that_it_is_fine(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

#[then("the site refuses to start")]
fn the_site_refuses_to_start(world: &mut TestControlSite) {
    assert!(world.refusal.is_some(), "The site started.");
}

// By the setting's name, as the TypeScript site's refusal is held to it: the refusal is read by
// whoever left the token in the settings, and it is the setting they have to find.
#[then("the refusal names the token")]
fn the_refusal_names_the_token(world: &mut TestControlSite) {
    let refusal = world.refusal.as_deref().expect("The site started.");
    assert!(refusal.contains("TEST_CONTROL_TOKEN"), "{refusal}");
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = TestControlSite::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(built) = world.and_then(|world| world.built.take()) {
                    built.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/test_control.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
