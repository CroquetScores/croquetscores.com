//! Every request logged as it arrives and once it is answered (`requests/address_to_log.feature`).
//!
//! Two lines a request, at Info: `incoming request`, with what it asked under `req`, and
//! `request completed`, with the status it was answered with under `res` and how long that took
//! in milliseconds. Both name the request by `reqId`, as every other line a request writes does
//! (errors.rs), so that what one request did can be found among the rest.
//!
//! The address is written without what lets somebody act as a reader (`requests/address_to_log.rs`): the log
//! is kept for longer than a link is good for, and read by whoever looks after the site, none of
//! whom need it. The address the request came from is the one it is counted as coming from
//! (`requests/trusted_proxy.rs`).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use axum::middleware::{Next, from_fn};
use axum::response::Response;

use crate::requests::address_to_log::address_to_log;
use crate::requests::trusted_proxy::{Believed, counted_from, forwarded_for};
use crate::serving::site::host_of;

/// The name the lines a request writes call it by, as [`request_name`] makes it.
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

/// What a request's name is written in after `req-`: lower-case letters and digits, leaving out
/// `l`, `o`, `0` and `1`, which are read as each other when a name is copied by hand. Thirty-two
/// of them, so that each is five bits of what the name is made from.
const NAME_LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// How many letters follow `req-`. Fifty bits: two names alike are about as likely as not only
/// after some forty million requests, far more than the journal keeps.
const NAME_LENGTH: usize = 10;

/// A name for a request that no other is given (`requests/log.feature`): random, rather than
/// counted, since a count starts again with the site, and the journal keeps the requests of
/// every run. Each is as long as every other, so that none is found within another, as `req-1` is
/// within `req-10`. Made from the randomness the reference of an unhandled error is
/// (`errors.rs`), which never fails.
#[must_use]
pub fn request_name() -> String {
    let mut bits = uuid::Uuid::new_v4().as_u128();
    let mut name = String::with_capacity("req-".len() + NAME_LENGTH);
    name.push_str("req-");
    for _ in 0..NAME_LENGTH {
        name.push(char::from(NAME_LETTERS[(bits % 32) as usize]));
        bits /= 32;
    }
    name
}

/// The router given, with every request to it logged as it arrives and once it is answered, and
/// named for the rest of its lines by a [`RequestId`] in its extensions. A forwarded address is
/// believed only from one of `trusted_proxies`.
///
/// Laid over everything else, so that a request is logged whatever answers it, and so that the
/// time it took is the whole of it.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn log_requests<S>(router: Router<S>, trusted_proxies: &[String]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let believed = Arc::new(Believed::of(trusted_proxies));
    router.layer(from_fn(move |request: Request, next: Next| {
        let believed = Arc::clone(&believed);
        async move { logged(believed.as_ref().as_ref(), request, next).await }
    }))
}

async fn logged(believed: Option<&Believed>, mut request: Request, next: Next) -> Response {
    let started = Instant::now();
    let id = request_name();
    let url = request
        .uri()
        .path_and_query()
        .map_or_else(|| request.uri().path(), |url| url.as_str());
    let url = address_to_log(url);
    let host = host_of(&request, believed);
    // Read where there is a connection to read it from, which there is on every request the
    // server listening for the site hands on: a line is never what makes a request fail.
    let connection = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(connection)| *connection);
    let remote_address = connection.map(|connection| {
        counted_from(connection.ip(), &forwarded_for(request.headers()), believed)
    });
    let version = request
        .headers()
        .get("accept-version")
        .and_then(|version| version.to_str().ok());
    tracing::info!(
        reqId = %id,
        req.method = %request.method(),
        req.url = %url,
        req.version = version,
        req.host = host.as_deref(),
        req.remoteAddress = remote_address.as_deref(),
        req.remotePort = connection.map(|connection| connection.port()),
        "incoming request"
    );
    request.extensions_mut().insert(RequestId(id.clone()));

    let response = next.run(request).await;
    tracing::info!(
        reqId = %id,
        res.statusCode = response.status().as_u16(),
        responseTime = started.elapsed().as_secs_f64() * 1000.0,
        "request completed"
    );
    response
}
