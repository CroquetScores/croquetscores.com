//! Every request logged as it arrives and once it is answered, as Fastify logs each request of
//! the TypeScript site (`address_to_log.feature`).
//!
//! Two lines a request, at Info: `incoming request`, with what it asked under `req`, and
//! `request completed`, with the status it was answered with under `res` and how long that took
//! in milliseconds. Both name the request by `reqId`, as every other line a request writes does
//! (errors.rs), so that what one request did can be found among the rest.
//!
//! The address is written without what lets somebody act as a reader (`address_to_log.rs`): the log
//! is kept for longer than a link is good for, and read by whoever looks after the site, none of
//! whom need it. The address the request came from is the one it is counted as coming from
//! (`trusted_proxy.rs`), as Fastify writes the address it believes.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use axum::middleware::{Next, from_fn};
use axum::response::Response;

use crate::address_to_log::address_to_log;
use crate::site::host_of;
use crate::trusted_proxy::{Believed, counted_from, forwarded_for};

/// The name the lines a request writes call it by, as Fastify's `reqId` is: `req-` and how many
/// requests had arrived by then, this one with them.
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

/// The router given, with every request to it logged as it arrives and once it is answered, and
/// named for the rest of its lines by a [`RequestId`] in its extensions. A forwarded address is
/// believed only from one of `trusted_proxies`.
///
/// Laid over everything else, so that a request is logged whatever answers it, as Fastify logs a
/// request before any hook is run, and so that the time it took is the whole of it.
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
    let arrived = Arc::new(AtomicU64::new(0));
    router.layer(from_fn(move |request: Request, next: Next| {
        let believed = Arc::clone(&believed);
        let number = arrived.fetch_add(1, Ordering::Relaxed) + 1;
        async move { logged(believed.as_ref().as_ref(), number, request, next).await }
    }))
}

async fn logged(
    believed: Option<&Believed>,
    number: u64,
    mut request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let id = format!("req-{number}");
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
