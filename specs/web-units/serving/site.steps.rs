//! The steps of `site.feature`, carried out against `src/crates/web/src/serving/site.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
use std::net::{IpAddr, SocketAddr};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{ConnectInfo, Request};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, HOST};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode};
use axum::routing::any;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_web::serving::site::{
    Placed, place_requests, served_as_of, site_name_of, website_of,
};
use cucumber::{World, given, then, when};
use tower::ServiceExt;

/// What a scenario has said of the site and of the request, and what came back: the extensions
/// the page was handed, where it was reached, and the answer.
#[derive(Debug, Default, World)]
struct Scene {
    trusted: Vec<String>,
    connection: Option<IpAddr>,
    forwarded_host: Option<String>,
    unreadable_forwarded_host: bool,
    reached: Option<Extensions>,
    answer: Option<Answer>,
    refused: Option<bool>,
}

/// What the site answered a request with.
#[derive(Debug)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    extensions: Extensions,
    body: String,
}

impl Scene {
    // A router with the placing laid over one page, which answers every address and keeps what
    // it was handed, rather than the whole site: where a request is placed does not depend on
    // what a page holds. It is asked in process, so no socket is opened.
    /// Asks for `address` with `method`, as `host` if one is given, and keeps the answer and what
    /// the page was handed.
    ///
    /// # Panics
    ///
    /// Where the proxy the site is told of is neither an address nor a range, as `place_requests`
    /// says, or the request cannot be made with `host`, or the answer is not text.
    async fn ask(&mut self, method: &str, address: &str, host: Option<&str>) {
        let reached = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&reached);
        let page = Router::new().fallback(any(move |request: Request| async move {
            *kept.lock().unwrap_or_else(PoisonError::into_inner) =
                Some(request.extensions().clone());
            "a page"
        }));
        let router = place_requests(page, &self.trusted);

        let mut request = Request::builder().method(method).uri(address);
        if let Some(host) = host {
            request = request.header(HOST, host);
        }
        if let Some(forwarded) = &self.forwarded_host {
            request = request.header("x-forwarded-host", forwarded);
        }
        if self.unreadable_forwarded_host {
            // Bytes that are no text in any encoding a header is read in.
            let unreadable =
                HeaderValue::from_bytes(&[0xff, 0xfe]).expect("bytes a header may hold");
            request = request.header("x-forwarded-host", unreadable);
        }
        let mut request = request
            .body(Body::empty())
            .expect("The request could not be made.");
        if let Some(connection) = self.connection {
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::new(connection, 40_000)));
        }
        let answer = router
            .oneshot(request)
            .await
            .expect("A router does not fail to answer.");
        let status = answer.status();
        let headers = answer.headers().clone();
        let extensions = answer.extensions().clone();
        let body = to_bytes(answer.into_body(), usize::MAX)
            .await
            .expect("The answer could not be read.");
        self.answer = Some(Answer {
            status,
            headers,
            extensions,
            body: String::from_utf8(body.to_vec()).expect("The answer is not text."),
        });
        self.reached = reached
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }

    /// What the site answered.
    ///
    /// # Panics
    ///
    /// Where the scenario has asked for nothing.
    fn answer(&self) -> &Answer {
        self.answer.as_ref().expect("Nothing has been asked for.")
    }

    /// What the page was handed when it was reached.
    ///
    /// # Panics
    ///
    /// Where the page was not reached.
    fn reached(&self) -> &Extensions {
        self.reached.as_ref().expect("The page was not reached.")
    }
}

/// The website `host` names.
///
/// # Panics
///
/// Where `host` names no website.
fn website(host: &str) -> Website {
    Website::from_str(host).expect("a website")
}

#[given(expr = "a site")]
fn a_site(_scene: &mut Scene) {}

#[given(expr = "a site told that the proxy at {string} forwards requests to it")]
fn a_site_told_that_the_proxy_forwards(scene: &mut Scene, proxy: String) {
    scene.trusted = vec![proxy];
}

/// Has the request come from the address `address`.
///
/// # Panics
///
/// Where `address` is not an IP address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the request comes from {string}")]
fn the_request_comes_from(scene: &mut Scene, address: String) {
    scene.connection = Some(address.parse().expect("an IP address"));
}

#[given(expr = "the request was forwarded for {string}")]
fn the_request_was_forwarded_for(scene: &mut Scene, host: String) {
    scene.forwarded_host = Some(host);
}

#[given(expr = "the request was then forwarded for a host that cannot be read")]
fn the_request_was_then_forwarded_for_a_host_that_cannot_be_read(scene: &mut Scene) {
    scene.unreadable_forwarded_host = true;
}

/// Asks for a page as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "a page is asked for as {string}")]
async fn a_page_is_asked_for_as(scene: &mut Scene, host: String) {
    scene.ask("GET", "/a-page", Some(&host)).await;
}

/// Asks for a page, saying no host.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, or
/// the answer is not text.
#[when(expr = "a page is asked for with no host")]
async fn a_page_is_asked_for_with_no_host(scene: &mut Scene) {
    scene.ask("GET", "/a-page", None).await;
}

/// Posts a form as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "a form is posted as {string}")]
async fn a_form_is_posted_as(scene: &mut Scene, host: String) {
    scene.ask("POST", "/a-form", Some(&host)).await;
}

/// Asks for an address of the API as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "the API is asked for as {string}")]
async fn the_api_is_asked_for_as(scene: &mut Scene, host: String) {
    scene.ask("GET", "/api/tournaments", Some(&host)).await;
}

/// Asks for the health check as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "the health check is asked for as {string}")]
async fn the_health_check_is_asked_for_as(scene: &mut Scene, host: String) {
    scene.ask("GET", "/api/site/health", Some(&host)).await;
}

/// Asks for the health check, with a query after it, as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "the health check is asked for with a query as {string}")]
async fn the_health_check_is_asked_for_with_a_query_as(scene: &mut Scene, host: String) {
    scene
        .ask("GET", "/api/site/health?probe=1", Some(&host))
        .await;
}

/// Asks for an address beneath the health check as `host`.
///
/// # Panics
///
/// As `Scene::ask` does: where the proxy the site is told of is neither an address nor a range, the
/// request cannot be made with the host `host`, or the answer is not text.
#[when(expr = "an address beneath the health check is asked for as {string}")]
async fn an_address_beneath_the_health_check_is_asked_for_as(scene: &mut Scene, host: String) {
    scene.ask("GET", "/api/site/health/more", Some(&host)).await;
}

/// Asks which website a request is for that was never placed on one, and keeps whether that was
/// refused.
#[when(expr = "a request that was never placed is asked which website it is for")]
fn a_request_that_was_never_placed_is_asked(scene: &mut Scene) {
    let never_placed = Extensions::new();
    scene.refused = Some(catch_unwind(AssertUnwindSafe(|| website_of(&never_placed))).is_err());
}

/// Checks that asking which website an unplaced request is for was refused.
///
/// # Panics
///
/// Where asking was not refused, or the scenario has not asked.
#[then(expr = "asking is refused")]
fn asking_is_refused(scene: &mut Scene) {
    assert_eq!(scene.refused, Some(true));
}

/// Checks that the request reached the page.
///
/// # Panics
///
/// Where the page was not reached.
#[then(expr = "the page is reached")]
fn the_page_is_reached(scene: &mut Scene) {
    assert!(scene.reached.is_some(), "The page was not reached.");
}

/// Checks that the request was answered before it reached the page.
///
/// # Panics
///
/// Where the page was reached.
#[then(expr = "the page is not reached")]
fn the_page_is_not_reached(scene: &mut Scene) {
    assert!(scene.reached.is_none(), "The page was reached.");
}

/// Checks that the request is for the website `host` names, as far as what is kept and read.
///
/// # Panics
///
/// Where the page was not reached, `host` names no website, or the request is for another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the request is for {string}")]
fn the_request_is_for(scene: &mut Scene, host: String) {
    assert_eq!(website_of(scene.reached()), website(&host));
}

/// Checks that the request was served as the website `host` names, by the address it came by.
///
/// # Panics
///
/// Where the page was not reached, `host` names no website, or the request was served as another
/// one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the request was served as {string}")]
fn the_request_was_served_as(scene: &mut Scene, host: String) {
    assert_eq!(served_as_of(scene.reached()), website(&host));
}

/// Checks that the site serving the request is called `name`.
///
/// # Panics
///
/// Where the page was not reached, or the site serving it is called something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site serving it is called {string}")]
fn the_site_serving_it_is_called(scene: &mut Scene, name: String) {
    assert_eq!(site_name_of(scene.reached()), name);
}

/// Checks that the answer says it was served as the website `host` names.
///
/// # Panics
///
/// Where the scenario has asked for nothing, the answer says nothing of where it was placed, `host`
/// names no website, or the answer was served as another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer says it was served as {string}")]
fn the_answer_says_it_was_served_as(scene: &mut Scene, host: String) {
    let placed = scene
        .answer()
        .extensions
        .get::<Placed>()
        .expect("The answer says nothing of where it was placed.");
    assert_eq!(placed.served_as, website(&host));
}

/// Checks that the answer's status is `status`.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer's status is not `status`.
#[then(expr = "the site answers {int}")]
fn the_site_answers(scene: &mut Scene, status: u16) {
    assert_eq!(scene.answer().status.as_u16(), status);
}

/// The header `name` of the answer.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer has no `name` header or one that is not
/// text.
fn header<'a>(scene: &'a Scene, name: &axum::http::HeaderName) -> &'a str {
    scene
        .answer()
        .headers
        .get(name)
        .unwrap_or_else(|| panic!("The answer has no {name} header."))
        .to_str()
        .expect("The header is not text.")
}

/// Checks that the answer is a page in UTF-8.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer is not a page in UTF-8.
#[then(expr = "the answer is a page")]
fn the_answer_is_a_page(scene: &mut Scene) {
    assert_eq!(header(scene, &CONTENT_TYPE), "text/html; charset=utf-8");
}

/// Checks that the answer is JSON in UTF-8.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer is not JSON in UTF-8.
#[then(expr = "the answer is JSON")]
fn the_answer_is_json(scene: &mut Scene) {
    assert_eq!(
        header(scene, &CONTENT_TYPE),
        "application/json; charset=utf-8"
    );
}

/// Checks that the answer is JSON whose error is `code`.
///
/// # Panics
///
/// Where the scenario has asked for nothing, the answer is not JSON, or its error is not `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer carries the code {string}")]
fn the_answer_carries_the_code(scene: &mut Scene, code: String) {
    let read: serde_json::Value =
        serde_json::from_str(&scene.answer().body).expect("The answer is not JSON.");
    assert_eq!(read["error"], code);
}

/// Checks that the answer tells whoever has it not to keep it.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer does not say it is not to be kept.
#[then(expr = "the answer is not to be kept")]
fn the_answer_is_not_to_be_kept(scene: &mut Scene) {
    assert_eq!(header(scene, &CACHE_CONTROL), "no-store");
}

/// What the runner carries out of these steps: `site.feature`, by a world that needs no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Scene>("specs/web-units/serving/site.feature")
}
