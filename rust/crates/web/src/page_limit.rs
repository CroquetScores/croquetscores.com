//! How often an address may ask for pages (`page_rate_limit.feature`).
//!
//! Every public page is drawn from the database, so a program that opens them faster than a
//! reader could holds every connection the site has, and the readers who come in the meantime are
//! told the site is busy. Counting pages by address and refusing the ones past the allowance keeps
//! the site for them.
//!
//! Counted by the site's clock and not the machine's, unlike the site's files (assets.rs), because
//! what is specified is that the count starts again when a minute is over, which the scenarios can
//! only say by moving the site's clock. A fixed minute from an address's first page is what it is,
//! as the TypeScript site's is.
//!
//! Counted in this process, as the site's other limits are. A second copy of the site would count
//! for itself, which is accepted while there is one.

use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use croquetscores_application::failure::Failure;

use crate::assets::ASSETS_PATH;
use crate::errors::{Failed, WithStatus};
use crate::reader::signed_in;
use crate::requested_at::Clock;
use crate::trusted_proxy::{Believed, counted_from};

/// What a refusal is named by, for a program to tell it from any other.
pub const PAGES_PER_MINUTE: &str = "RateLimit.PagesPerMinute";

/// A minute, in milliseconds, which is what the clock is read in here.
const A_MINUTE: i64 = 60 * 1000;

/// How many addresses are counted at once: more than a site has readers in a minute, so that the
/// count cannot grow without end under a program that makes its addresses up.
const ADDRESSES_COUNTED: usize = 100_000;

/// What is served that is not a page of its own: the files a page is made of, which a page asks
/// for several of at once, and what the API and the test control answer, each of which has its own
/// limit or none.
const NOT_PAGES: [&str; 4] = [ASSETS_PATH, "/admin/assets/", "/api/", "/__test/"];

fn is_a_page(request: &Request) -> bool {
    let method = request.method();
    if method != Method::GET && method != Method::HEAD {
        return false;
    }
    let path = request.uri().path();
    !NOT_PAGES.iter().any(|prefix| path.starts_with(prefix))
}

/// The router given, with a page asked for by an address that has already asked for
/// `requests_a_minute` in the minute since its first refused with 429 and how long to wait.
///
/// A reader who is signed in is not counted: the site knows who they are, and an address shared
/// by a club or a school is not made to stand for all of them. So this is laid beneath what knows
/// the reader (reader.rs), which has decided by the time a request reaches it. The address is the
/// one `trusted_proxies` say a request is to be read as coming from (`trusted_proxy.rs`), so that
/// behind a load balancer it is the reader's and not the balancer's; and the moment is read from
/// `clock` as the request reaches it.
///
/// A layer, and so it covers only the routes and the fallback already on the router: laid once
/// the pages are on it.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn limit_pages<S>(
    router: Router<S>,
    requests_a_minute: u32,
    clock: Clock,
    trusted_proxies: &[String],
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let limit = Arc::new(Limit {
        believed: Believed::of(trusted_proxies),
        most: requests_a_minute,
        clock,
        counts: Mutex::new(Counts::default()),
    });
    router.layer(from_fn_with_state(limit, limited))
}

/// How often a page may be asked for, and how often each address has.
struct Limit {
    believed: Option<Believed>,
    most: u32,
    clock: Clock,
    counts: Mutex<Counts>,
}

async fn limited(State(limit): State<Arc<Limit>>, request: Request, next: Next) -> Response {
    if !is_a_page(&request) || signed_in(request.extensions()) {
        return next.run(request).await;
    }
    // As for the site's files: a request with no address of its connection is a server put
    // together wrongly, and is refused so that it is noticed the first time a page is drawn,
    // since counted as though from one address every reader would share one reader's allowance.
    let Some(ConnectInfo(connection)) = request.extensions().get::<ConnectInfo<SocketAddr>>()
    else {
        return Failed(Failure::from(
            "A page was asked for over a connection with no address.",
        ))
        .into_response();
    };
    let forwarded: Vec<&str> = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|written| written.to_str().ok())
        .collect();
    let address = counted_from(connection.ip(), &forwarded, limit.believed.as_ref());

    let wait = {
        let mut counts = limit.counts.lock().unwrap_or_else(PoisonError::into_inner);
        // Read under the lock, so that the counts are begun in the order of the moments they
        // began at, which is what forgetting the ones that are over relies on.
        let now = (limit.clock)().timestamp().as_millisecond();
        counts.ask(address, now, limit.most)
    };
    match wait {
        None => next.run(request).await,
        Some(seconds) => told_to_wait(seconds),
    }
}

// Refused as a failure whose status it chose, so that it is answered as errors.rs answers any
// other, a page with the site's shell or the API's shape, and logged as information and not as a
// warning: an address that has used its allowance is nothing to look at.
fn told_to_wait(seconds: i64) -> Response {
    let refusal = WithStatus::new(
        StatusCode::TOO_MANY_REQUESTS,
        format!("Too many requests. Try again in {seconds}s."),
    )
    .coded(PAGES_PER_MINUTE)
    .logged_as_information();
    let mut response = Failed(Box::new(refusal)).into_response();
    response
        .headers_mut()
        .insert(RETRY_AFTER, HeaderValue::from(seconds));
    response
}

/// Each address's count, which begins with the address's first page and is over a minute after.
#[derive(Default)]
struct Counts {
    by_address: HashMap<String, Count>,
    /// When each count still kept began, and whose it is, in the order they began, so that the
    /// counts that are over are found at the front without looking at the rest: a program making
    /// up addresses is not made to cost the site a walk through every one it has made. An entry
    /// for a count begun again since is left where it is, and passed over when it is reached.
    begun: VecDeque<(i64, String)>,
}

struct Count {
    began: i64,
    asked: u32,
}

impl Counts {
    /// Counts one page asked for from `address` at `now`, and says how many whole seconds it has
    /// to wait where it has asked for more than `most` this minute.
    fn ask(&mut self, address: String, now: i64, most: u32) -> Option<i64> {
        while self
            .begun
            .front()
            .is_some_and(|(began, _)| began.saturating_add(A_MINUTE) <= now)
        {
            self.forget_oldest();
        }
        // Its own minute is asked of as well, and not left to the front of the queue: a clock
        // set back leaves a count that is over behind one that is not.
        let over = self
            .by_address
            .get(&address)
            .is_none_or(|count| count.began.saturating_add(A_MINUTE) <= now);
        if over {
            self.by_address.remove(&address);
            // Still full: every address is within its minute. The oldest goes, which is the one
            // nearest to being forgotten anyway.
            while self.by_address.len() >= ADDRESSES_COUNTED {
                self.forget_oldest();
            }
            self.begun.push_back((now, address.clone()));
            self.by_address.insert(
                address.clone(),
                Count {
                    began: now,
                    asked: 0,
                },
            );
        }
        let count = self.by_address.get_mut(&address)?;
        count.asked = count.asked.saturating_add(1);
        // In whole seconds, rounded up, and never nought, so that a reader who waits as long as
        // they are told is let through.
        (count.asked > most).then(|| {
            let left = count.began.saturating_add(A_MINUTE).saturating_sub(now);
            ((left + 999) / 1000).max(1)
        })
    }

    // The count the front of the queue is for, unless it has been begun again since, when the
    // entry is all that goes.
    fn forget_oldest(&mut self) {
        if let Some((began, address)) = self.begun.pop_front()
            && self
                .by_address
                .get(&address)
                .is_some_and(|count| count.began == began)
        {
            self.by_address.remove(&address);
        }
    }
}
