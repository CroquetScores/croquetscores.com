//! What the example routes of `errors.feature`, `error_report.feature` and
//! `database_unavailable.feature` share: the example command sent for a range a caller gives as a
//! form, the range sent as one, and the English words the pages are checked against. Included by
//! those features' steps, each of which mounts the routes at addresses of its own.
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::Stamp;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::requests::requested_at::RequestedAt;
use croquetscores_web::serving::errors::Failed;

use crate::example_requests::{ExampleCommand, ExampleRange};

/// A range as a caller sends it, as a form's fields: whatever the scenario gave, and nothing for
/// what it did not, or for what is not a whole number. Read field by field rather than handed to a
/// deserializer, since nothing here needs more than three numbers out of it.
pub fn range_from(body: &Bytes) -> ExampleRange {
    let mut range = ExampleRange::default();
    for (name, value) in url::form_urlencoded::parse(body) {
        let number = value.parse().ok();
        match name.as_ref() {
            "start" => range.start = number,
            "end" => range.end = number,
            "step" => range.step = number,
            _ => {}
        }
    }
    range
}

/// A route that sends the example command for the range it is given, as any route sends a command:
/// stamped with the moment the request arrived, and answering with whatever failed for the errors
/// to say.
///
/// # Panics
///
/// As `Mediator::send` does: where a behaviour or the example command's handler panics.
pub async fn sends(
    State(mediator): State<Arc<Mediator>>,
    at: RequestedAt,
    body: Bytes,
) -> Result<String, Failed> {
    let stamp = Stamp::new(at.moment(), None);
    Ok(mediator
        .send(ExampleCommand::new(stamp, range_from(&body)))
        .await?)
}

/// A request to `address` that sends `range` as a form's fields, leaving out what the range does
/// not say, as `range_from` reads it back.
///
/// # Panics
///
/// Where `address` is not one a request can be made to.
pub fn sending(method: Method, address: &str, range: ExampleRange) -> Request<Body> {
    let sent: String = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(
            [
                ("start", range.start),
                ("end", range.end),
                ("step", range.step),
            ]
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?.to_string()))),
        )
        .finish();
    Request::builder()
        .method(method)
        .uri(address)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(sent))
        .expect("The request could not be made.")
}

/// The English words for `key`.
///
/// # Panics
///
/// Where English has no words for `key`.
pub fn words(key: &str) -> String {
    ENGLISH
        .words
        .get(key)
        .unwrap_or_else(|| panic!("English has no words for {key}."))
        .clone()
}
