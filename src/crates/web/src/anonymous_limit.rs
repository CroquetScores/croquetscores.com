//! How often the routes that answer with no session may be asked by one address
//! (`anonymous_limit.feature`, and the limit of `help_search.feature`).
//!
//! Every route of `/api/site` but three answers only a reader who is signed in. The three answer
//! whoever asks, so each is limited here, in one place, or left out with the reason: the help's
//! search, with an allowance of its own that its form at /help shares; whether the website offers
//! Advantage Golf Croquet; and the health check, which is left out. The load balancer, the
//! container's check and the deployment ask it often and from one or two addresses, and a refused
//! health check says a working site is down, which is worse than anything a limit would prevent.
//!
//! Counted by the machine's clock, as the site's files are (assets.rs), in this process, as the
//! site's other limits are.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{CACHE_CONTROL, RETRY_AFTER};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use croquetscores_application::failure::Failure;

use crate::advantage_golf_croquet::ADVANTAGE_OFFERED_API_PATH;
use crate::assets::Counts;
use crate::errors::{Failed, WithStatus};
use crate::help_search::{QUESTIONS_A_MINUTE, asks_a_question};
use crate::reader::signed_in;
use crate::trusted_proxy::{Believed, counted_by, forwarded_for};

/// How many times one address may ask whether Advantage is offered in a minute. The admin asks
/// once each time a screen that offers it is opened, so sixty is far above anything a person
/// does.
pub const ADVANTAGE_ASKED_A_MINUTE: u32 = 60;

/// Which requests an allowance counts, and how many of them one address may make in a minute.
struct Allowance {
    counts_it: fn(&Request) -> bool,
    most: u32,
    counts: Mutex<Counts>,
}

impl Allowance {
    fn of(counts_it: fn(&Request) -> bool, most: u32) -> Self {
        Self {
            counts_it,
            most,
            counts: Mutex::new(Counts::default()),
        }
    }
}

struct Limit {
    believed: Option<Believed>,
    allowances: Vec<Allowance>,
}

// A question to the help counts whoever asks it, since readers and administrators are answered
// alike (`help_search.feature`), by the API and by the form in one count, since two would allow
// twice what is meant. Only a request that asks something is counted: opening the help is not
// asking it, and a reader is never turned away from the help for reading it.
fn asks_the_help(request: &Request) -> bool {
    asks_a_question(
        request.method(),
        request.uri().path(),
        request.uri().query(),
    )
}

// A reader who is signed in is not counted, as for the pages (page_limit.rs): the site knows who
// they are, and the managers of a club who share one address do not share one allowance.
fn asks_whether_advantage_is_offered(request: &Request) -> bool {
    request.uri().path() == ADVANTAGE_OFFERED_API_PATH && !signed_in(request.extensions())
}

/// The router given, with each request that asks the help a question, or asks without a session
/// whether Advantage is offered, refused with 429 and how long to wait where its address has
/// already asked as often as that allows in the minute since its first. Each is counted apart, so
/// that a reader searching the help does not spend what the admin asks.
///
/// The address is the one `trusted_proxies` say a request is to be read as coming from
/// (`trusted_proxy.rs`), so that behind a load balancer it is the reader's and not the
/// balancer's. Laid beneath what knows the reader (reader.rs), which has decided by the time a
/// request reaches it.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn limit_anonymous_requests<S>(router: Router<S>, trusted_proxies: &[String]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let limit = Arc::new(Limit {
        believed: Believed::of(trusted_proxies),
        allowances: vec![
            Allowance::of(asks_the_help, QUESTIONS_A_MINUTE),
            Allowance::of(asks_whether_advantage_is_offered, ADVANTAGE_ASKED_A_MINUTE),
        ],
    });
    router.layer(from_fn_with_state(limit, limited))
}

async fn limited(State(limit): State<Arc<Limit>>, request: Request, next: Next) -> Response {
    let Some(allowance) = limit
        .allowances
        .iter()
        .find(|allowance| (allowance.counts_it)(&request))
    else {
        return next.run(request).await;
    };
    // As for the site's files: a request with no address of its connection is a server put
    // together wrongly, and is refused so that it is noticed, since counted as though from one
    // address every reader would share one reader's allowance.
    let Some(ConnectInfo(connection)) = request.extensions().get::<ConnectInfo<SocketAddr>>()
    else {
        return Failed(Failure::from(
            "A request limited by its address came over a connection with no address.",
        ))
        .into_response();
    };
    let forwarded = forwarded_for(request.headers());
    let address = counted_by(connection.ip(), &forwarded, limit.believed.as_ref());
    let wait = allowance
        .counts
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .ask(address, Instant::now(), allowance.most);
    match wait {
        None => next.run(request).await,
        Some(wait) => told_to_wait(wait),
    }
}

// Refused as a failure whose status it chose, so that it is answered as errors.rs answers any
// other, a page with the site's shell or the API's shape; with no code; and logged as
// information, since an address that has used its allowance is nothing to look at. The answer
// that says to wait is for the one who asked, now, and is kept by nothing.
fn told_to_wait(wait: Duration) -> Response {
    // In whole seconds, rounded up, so that a reader who waits as long as they are told is let
    // through.
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let refusal = WithStatus::new(
        StatusCode::TOO_MANY_REQUESTS,
        format!("Rate limit exceeded, retry in {seconds} seconds"),
    )
    .logged_as_information();
    let mut response = Failed(Box::new(refusal)).into_response();
    let headers = response.headers_mut();
    headers.insert(RETRY_AFTER, HeaderValue::from(seconds));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
