//! The site's test control, in `test_control.rs`: what a call to it said, and how it is answered.

use super::accounts::AccountsToControl;
use crate::requests::requested_at::{Clock, moment_of};
use crate::serving::errors::Failed;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::response::Response;
use croquetscores_application::mediator::failure::{Failure, as_refusal};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use jiff::Timestamp;
use serde_json::Value;

// More than a moment could ever be written in. The API's limit on a body, as the event store's
// control has it (test_control/event_store.rs).
pub(super) const BODY_LIMIT: usize = 1024 * 1024;

// What a call to the control says in its body: read only when it is sent as JSON, and up to that
// site's limit. A body that is not JSON, or is too large, says nothing.
pub(crate) async fn body_of(request: Request) -> Option<Value> {
    let (parts, body) = request.into_parts();
    said_in(&parts.headers, body).await
}

// What `body`, sent with `headers`, says, read as `body_of` reads a call's, for a call whose other
// parts are kept to be handed on.
pub(super) async fn said_in(headers: &HeaderMap, body: Body) -> Option<Value> {
    let json = headers
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    if !json {
        return None;
    }
    let bytes = to_bytes(body, BODY_LIMIT).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

// A call refused for what it asked, answered with the code alone.
pub(crate) fn refused(code: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": code }).to_string(),
    )
        .into_response()
}

// What the query's field `name` says, as a form's field is written, or nothing where it says none.
pub(crate) fn asked_in(request: &Request, name: &str) -> String {
    field_in(request, name).unwrap_or_default()
}

// What the query's field `name` says, as a form's field is written, where the query has the field,
// even empty.
pub(super) fn field_in(request: &Request, name: &str) -> Option<String> {
    request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(field, _)| field == name)
            .map(|(_, said)| said.into_owned())
    })
}

// The id of the account the address `"manager"` names in `said`, as it is written, which the
// control sends a command as. An address that is not written, that breaks the rules for one, or
// that has no account, is refused, so that the scenario that named it is told why.
pub(crate) async fn manager_named(
    accounts: &dyn AccountsToControl,
    said: &Value,
) -> Result<String, Failure> {
    let written = needed(said, "manager", "A manager")?;
    let id = accounts
        .account_at(&EmailAddress::new(written).map_err(as_refusal)?)
        .await?
        .ok_or_else(|| {
            Refused::new(
                "TestControl.NoAccount",
                format!("No account for {written}."),
            )
        })?;
    Ok(id.value().to_owned())
}

// What the field `name` of `said` says, as text that is not blank, or refused as `what` being
// needed.
pub(crate) fn needed<'a>(said: &'a Value, name: &str, what: &str) -> Result<&'a str, Failure> {
    said.get(name)
        .and_then(Value::as_str)
        .filter(|written| !written.trim().is_empty())
        .ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotWritable",
                format!("{what} is needed."),
            )) as Failure
        })
}

/// The moment `"at"` names, or the moment the site believes it is where it names none. The harness
/// sends the moment a scenario set up at with every call that makes or changes a tournament, so
/// that what is made is said to have changed exactly then and not a few milliseconds after the
/// clock was set, which a scenario asking what changed since that very moment would see.
///
/// # Panics
///
/// Never in practice: only where a clock reads a moment the site cannot hold, which none does.
pub(crate) fn stamped(said: &Value, clock: &Clock) -> Result<ReadOnlyDate, Failure> {
    let Some(written) = said.get("at").and_then(Value::as_str) else {
        return Ok(moment_of(&clock()));
    };
    written
        .parse::<jiff::Timestamp>()
        .ok()
        .and_then(|moment| ReadOnlyDate::from_millis(moment.as_millisecond()).ok())
        .ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotAMoment",
                "The moment is not one.",
            )) as Failure
        })
}

// What the control made, answered as made, with `told` of it.
pub(crate) fn made_as(told: &Value) -> Response {
    (
        StatusCode::CREATED,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        told.to_string(),
    )
        .into_response()
}

// A request of the control's own, sent once.
pub(super) fn request_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

// By the machine's clock and not the site's: the link it is confirmed by is good for a time from
// when it was made, and a scenario that has set the site's clock into the past must not find it
// already stale.
pub(super) fn by_the_machine() -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(
        Timestamp::now().as_millisecond(),
    )?)
}

// A call the control could not carry out for a refusal, answered as the request being wrong, with
// the reason, since a scenario that asked wrongly is told why. A fault of the site's, such as its
// database out of reach, is answered as one, so that it is not read as the scenario's mistake.
pub(crate) fn not_carried_out(failure: Failure) -> Response {
    match failure.downcast_ref::<Refused>() {
        Some(refusal) => wrong_request(refusal.message()),
        None => Failed(failure).into_response(),
    }
}

// A call the control could not carry out, answered as the request being wrong, with the reason.
pub(super) fn wrong_request(reason: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "message": reason }).to_string(),
    )
        .into_response()
}
