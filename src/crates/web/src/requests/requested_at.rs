//! When a request arrived (`requests/requested_at.feature`).
//!
//! Every command says when it was asked for, and nothing below the web tier reads a clock. So the
//! moment is decided here, once, as a request arrives, and a route hands it to whatever it sends by
//! taking [`RequestedAt`] as one of what it is given.
//!
//! Once, rather than wherever a route happens to make a command, because a request that sends two
//! commands asked for both at the same moment, however long the first took. And as the request
//! arrives, rather than when a route gets round to it, because that is when it was asked for.
//!
//! A layer reads the clock and puts what it read among the request's extensions, where a route
//! takes it from. Axum has no shape declared up front for a request to keep fast, which is what the
//! decoration is for, so there is nothing to declare: a request that has not been stamped simply
//! has no moment among its extensions, and a route that asks for one is refused (below).
//!
//! The clock answers with a reading in the zone the server is in, as a machine's clock does, and
//! the moment is the instant that reading is, held in UTC. So the zone the server is in has no
//! bearing on what a request is stamped with. In Rust nothing reads the server's zone unless it is
//! asked to, and the reading is where it would be asked: which is why the clock is handed one
//! with its zone, and not a bare instant, so that taking the reading's time of day as if it were
//! UTC's is a mistake the scenarios can catch.

use std::future::ready;
use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRequestParts, Request};
use axum::http::Extensions;
use axum::http::request::Parts;
use axum::middleware::map_request;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use jiff::ZonedDateTime;

use crate::serving::errors::Failed;

/// What the server reads the time from: the moment it is now, in the zone the server is in. The
/// machine's own, unless a scenario says otherwise.
pub type Clock = Arc<dyn Fn() -> ZonedDateTime + Send + Sync>;

/// The machine's clock, read in the zone the machine says it is in.
#[must_use]
pub fn machine_clock() -> Clock {
    Arc::new(ZonedDateTime::now)
}

/// The moment a request arrived, which a route takes as one of what it is given and hands to
/// every command it sends.
///
/// Made only here, so that nothing but the layer stamps a request, and no route can stamp one
/// again halfway through it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestedAt(ReadOnlyDate);

impl RequestedAt {
    /// The moment the request arrived.
    #[must_use]
    pub fn moment(self) -> ReadOnlyDate {
        self.0
    }
}

/// The router given, with every request to it stamped with the moment it arrived, read from
/// `clock`. A layer covers only the routes already on a router, so this is laid over the router
/// once its routes are on it.
pub fn stamp_requests<S>(router: Router<S>, clock: Clock) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(map_request(move |mut request: Request| {
        // Read as the request arrives, before the route it is for is reached.
        let arrived = RequestedAt(moment_of(&clock()));
        async move {
            request.extensions_mut().insert(arrived);
            request
        }
    }))
}

/// The instant the reading is, whatever zone it was read in. Also what the email queue is sent
/// what is due by (`email_queue_sending.rs`), which reads the same clock.
///
/// # Panics
///
/// Never in practice: only where a clock reads a moment the site cannot hold, and every moment jiff
/// can read is one the site can.
pub(crate) fn moment_of(reading: &ZonedDateTime) -> ReadOnlyDate {
    // Every moment jiff can read is a moment of the site's: its years run from -9999 to 9999, and
    // a moment of the site's may be some 270,000 years either side of 1970.
    ReadOnlyDate::from_millis(reading.timestamp().as_millisecond())
        .expect("Every moment a clock can read is one the site can hold.")
}

/// The year a request was made in, by the server's clock in UTC, whose tournaments every page's
/// navigation leads to: the year the home page's "All tournaments in" takes, and a tournament's
/// address has.
///
/// A request the layer never stamped is given the machine's year instead, rather than refused as
/// a route is below. This is no command, only where a link leads, and the page it is on, which
/// may be the one saying that something has gone wrong, is still owed its navigation. Only a
/// page drawn where the site was put together without the stamping is: every page the site
/// serves is stamped.
#[must_use]
pub fn this_year_of(extensions: &Extensions) -> i64 {
    extensions.get::<RequestedAt>().map_or_else(
        || moment_of(&ZonedDateTime::now()).utc_year(),
        |requested_at| requested_at.moment().utc_year(),
    )
}

/// A route given a request the layer never stamped is a mistake in how the site was put together,
/// and not something the reader did, so it is refused as the server's fault rather than handed a
/// moment made up on the spot: answered as any other failure of the server's own (errors.rs),
/// which says nothing of why, since how the site is put together is nothing the reader needs to
/// be told, and logs it for whoever does.
impl<S> FromRequestParts<S> for RequestedAt
where
    S: Send + Sync,
{
    type Rejection = Response;

    // Ready at once, since reading the stamp waits on nothing.
    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(parts.extensions.get::<Self>().copied().ok_or_else(|| {
            Failed(Failure::from(
                "A route was given a request never stamped with the moment it arrived.",
            ))
            .into_response()
        }))
    }
}
