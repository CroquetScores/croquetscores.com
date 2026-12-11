//! A request is answered to the end, whether or not whoever asked it is still there to be told.
//!
//! The server drops what it is doing for a request the moment its connection closes, which
//! stopped a change half made where the reader went on before it was answered: a player archived
//! from the admin, and the page opened again at once, closed the request that archived them, and
//! the archiving was rolled back with it. Node carries on with a request whose reader has gone, so
//! the TypeScript site kept the change, and a reader is right to expect that pressing a button did
//! what it said whether or not they waited to see it (players-tab.feature). So each request is
//! answered by a task of its own, which nothing but its own end stops.

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::IntoResponse;

/// The router given, with every request to it answered to the end by a task of its own, however
/// soon its connection closes.
///
/// Laid over everything else, so that nothing a request does, its lines in the log among them, is
/// cut short.
pub fn answer_to_the_end<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(|request: Request, next: Next| async move {
        match tokio::spawn(next.run(request)).await {
            Ok(response) => response,
            // A panic is carried on to where it would have been without the task, so that it
            // ends the connection as it did before.
            Err(failure) if failure.is_panic() => std::panic::resume_unwind(failure.into_panic()),
            // Only the runtime stopping cancels the task, and then there is nobody to answer.
            Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        }
    }))
}
