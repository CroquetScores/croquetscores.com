//! The steps of `requests/log.feature`, carried out against `src/crates/web/src/requests/log.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Request};
use axum::http::header::HOST;
use axum::routing::get;
use croquetscores_application::ports::logs::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::logs::log_lines::LogLines;
use croquetscores_web::requests::log::{RequestId, log_requests};
use cucumber::{World, given, then, when};
use serde_json::Value;
use tower::ServiceExt;
use tracing::instrument::WithSubscriber;
use tracing_subscriber::layer::SubscriberExt;

/// Where the scenarios' requests come from: the connection a proxy on the same machine would
/// make.
const CONNECTION: &str = "127.0.0.1:50000";

/// The proxies the site believes, the router the scenario's requests are made to, and what was
/// logged and told of the last of them.
#[derive(Debug, Default, World)]
struct Logging {
    believed: Vec<String>,
    forwarded_for: Option<String>,
    /// Made with the first request a scenario makes, and asked by every request after it, so that
    /// the requests are counted one after another as the site counts them.
    router: Option<Router>,
    /// What the last request was logged with, a line to each, read back as the objects they are.
    lines: Arc<Mutex<Vec<Value>>>,
    /// What the page was told the last request is called.
    told: Arc<Mutex<Option<String>>>,
    /// What each request the scenario made was named by the line it arrived with, in the order they
    /// were made.
    names: Vec<String>,
}

/// The router with the one thing under test, over a page that keeps what it was told the request
/// is called, and nothing else, so that an address it does not have is not there.
///
/// # Panics
///
/// Where a proxy the site believes is neither an address nor a range, as `log_requests` says.
fn router_of(world: &mut Logging) -> Router {
    let told = Arc::clone(&world.told);
    let believed = world.believed.clone();
    world
        .router
        .get_or_insert_with(|| {
            let page = Router::new().route(
                "/",
                get(move |request: Request| async move {
                    *told.lock().unwrap_or_else(PoisonError::into_inner) = request
                        .extensions()
                        .get::<RequestId>()
                        .map(|RequestId(id)| id.clone());
                }),
            );
            log_requests(page, &believed)
        })
        .clone()
}

/// Makes a request to `address`, from the scenarios' connection, and keeps the lines it was logged
/// with.
///
/// # Panics
///
/// Where a proxy the site believes is neither an address nor a range, as `log_requests` says, or
/// where `address`, or the address the request says it was forwarded from, cannot be sent in a
/// request, or where a line logged cannot be read as an object.
async fn asked(world: &mut Logging, address: &str) {
    let router = router_of(world);
    let mut request = Request::get(address).header(HOST, "croquetscores.com");
    if let Some(forwarded_for) = &world.forwarded_for {
        request = request.header("x-forwarded-for", forwarded_for);
    }
    let mut request = request
        .body(Body::empty())
        .expect("The request could not be made.");
    let connection: SocketAddr = CONNECTION.parse().expect("The connection is an address.");
    request.extensions_mut().insert(ConnectInfo(connection));

    world
        .lines
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
    let lines = Arc::clone(&world.lines);
    let written = LogLines::new(
        Severity::Info,
        Arc::new(|| ReadOnlyDate::from_millis(0).expect("The epoch is a moment.")),
        Arc::new(move |line: &str| {
            let read = serde_json::from_str(line).expect("A line logged is not an object.");
            lines
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(read);
        }),
    );
    router
        .oneshot(request)
        .with_subscriber(tracing_subscriber::registry().with(written))
        .await
        .expect("A router does not fail to answer.");
    let name = first(world)["reqId"]
        .as_str()
        .expect("The line a request arrived with names it.")
        .to_owned();
    world.names.push(name);
}

fn lines(world: &Logging) -> Vec<Value> {
    world
        .lines
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The first line the last request was logged with.
///
/// # Panics
///
/// Where nothing was logged.
fn first(world: &Logging) -> Value {
    lines(world).first().cloned().expect("Nothing was logged.")
}

/// The last line the last request was logged with.
///
/// # Panics
///
/// Where nothing was logged.
fn last(world: &Logging) -> Value {
    lines(world).last().cloned().expect("Nothing was logged.")
}

#[given(expr = "the site believes the proxy {string}")]
fn the_site_believes(world: &mut Logging, proxy: String) {
    world.believed.push(proxy);
}

#[given(expr = "the request says it was forwarded from {string}")]
fn forwarded_from(world: &mut Logging, address: String) {
    world.forwarded_for = Some(address);
}

/// Makes a request to `address`, and keeps the lines it was logged with.
///
/// # Panics
///
/// As `asked` does: where a proxy the site believes is neither an address nor a range, or where
/// `address`, or the address the request says it was forwarded from, cannot be sent in a request,
/// or where a line logged cannot be read as an object.
#[given(expr = "a request has been made to {string}")]
#[when(expr = "a request is made to {string}")]
async fn a_request_is_made(world: &mut Logging, address: String) {
    asked(world, &address).await;
}

/// Checks the first line logged says `said`.
///
/// # Panics
///
/// Where nothing was logged, or the first line says something else.
#[then(expr = "the first line logged says {string}")]
fn the_first_line_says(world: &mut Logging, said: String) {
    assert_eq!(first(world)["msg"], Value::from(said));
}

/// Checks the last line logged says `said`.
///
/// # Panics
///
/// Where nothing was logged, or the last line says something else.
#[then(expr = "the last line logged says {string}")]
fn the_last_line_says(world: &mut Logging, said: String) {
    assert_eq!(last(world)["msg"], Value::from(said));
}

/// Checks the first line logged holds `value` as the request's `field`.
///
/// # Panics
///
/// Where nothing was logged, or the first line holds something else, or nothing, as the request's
/// `field`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first line logged holds {string} as the request's {string}")]
fn the_first_line_holds(world: &mut Logging, value: String, field: String) {
    assert_eq!(first(world)["req"][&field], Value::from(value));
}

/// Checks the last line logged holds `value` as the answer's `field`.
///
/// # Panics
///
/// Where nothing was logged, or the last line holds something else, or nothing, as the answer's
/// `field`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last line logged holds {int} as the answer's {string}")]
fn the_last_line_holds(world: &mut Logging, value: u16, field: String) {
    assert_eq!(last(world)["res"][&field], Value::from(value));
}

/// Checks the last line logged holds how long answering took, as a number that is not negative.
///
/// # Panics
///
/// Where nothing was logged, or the last line holds no such number.
#[then(expr = "the last line logged holds how long answering took")]
fn the_last_line_holds_how_long(world: &mut Logging) {
    let took = last(world)["responseTime"].as_f64();
    assert!(
        took.is_some_and(|took| took >= 0.0),
        "The line says nothing of how long answering took."
    );
}

/// Makes `count` requests to `address`, one after another.
///
/// # Panics
///
/// As `asked` does.
#[given(expr = "{int} requests have been made to {string}")]
async fn requests_have_been_made(world: &mut Logging, count: usize, address: String) {
    for _ in 0..count {
        asked(world, &address).await;
    }
}

/// Starts the site again: the next request is made to a router made afresh, as one is when the
/// site starts, with nothing kept of the one before.
#[given("the site has started again")]
fn the_site_has_started_again(world: &mut Logging) {
    world.router = None;
}

/// The name the last request was logged with.
///
/// # Panics
///
/// Where no request was made.
fn last_name(world: &Logging) -> String {
    world.names.last().cloned().expect("No request was made.")
}

/// Checks the request was logged with two lines, each naming it, and alike.
///
/// # Panics
///
/// Where the request was not logged with two lines, or they name it differently, or one names it
/// nothing.
#[then("both lines logged name the request alike")]
fn both_lines_name_alike(world: &mut Logging) {
    let named = Value::from(last_name(world));
    let named_by: Vec<Value> = lines(world)
        .iter()
        .map(|line| line["reqId"].clone())
        .collect();
    assert_eq!(named_by, [named.clone(), named]);
}

/// Checks the last request is named differently from the one made before it.
///
/// # Panics
///
/// Where fewer than two requests were made, or the last two are named alike.
#[then("the request is named differently from the one before it")]
fn named_differently(world: &mut Logging) {
    let [.., before, last] = world.names.as_slice() else {
        panic!("Fewer than two requests were made.");
    };
    assert_ne!(before, last, "Two requests were named alike.");
}

/// Checks that no name a request was given is found within another's, nor is the same as it.
///
/// # Panics
///
/// Where one is.
#[then("no request's name is found within another's")]
fn no_name_within_another(world: &mut Logging) {
    for (at, name) in world.names.iter().enumerate() {
        let within = world
            .names
            .iter()
            .enumerate()
            .find(|(other_at, other)| *other_at != at && other.contains(name.as_str()));
        assert!(
            within.is_none(),
            "The name {name} is found within {:?}.",
            within.map(|(_, other)| other)
        );
    }
}

/// Checks the page was told the name the request's lines name it by.
///
/// # Panics
///
/// Where the page was told another name, or none.
#[then("the page was told the name both lines logged name the request")]
fn the_page_was_told(world: &mut Logging) {
    let told = world
        .told
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    assert_eq!(told, Some(last_name(world)));
}

/// What the runner carries out of these steps: `requests/log.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Logging>("specs/web-units/requests/log.feature")
}
