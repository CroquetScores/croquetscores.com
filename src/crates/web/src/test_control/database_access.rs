//! Database access, said and switched by the test control, as an administrator switches it for
//! maintenance.

use axum::response::IntoResponse;
use std::sync::Arc;

use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use croquetscores_application::ports::database::database_access::{
    DatabaseAccess, DatabaseAccessRefused, DatabaseAccessState,
};
use serde_json::Value;

use super::answering::{body_of, refused};
use crate::requests::requested_at::{Clock, moment_of};
use crate::serving::errors::Failed;

// Whether the site may use its database: `{"off": false}`, or `{"off": true}` with when it is
// expected back and the words readers are told, where there are any.
pub(super) async fn database_access_told(access: Arc<dyn DatabaseAccess>) -> Response {
    let told = match access.current().await {
        DatabaseAccessState::On => serde_json::json!({ "off": false }),
        DatabaseAccessState::Off {
            expected_back_at,
            words,
            ..
        } => {
            let mut told = serde_json::json!({
                "off": true,
                "expectedBackAt": expected_back_at.to_iso_string(),
            });
            if let Some(words) = words {
                told["words"] = Value::from(words);
            }
            told
        }
    };
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        told.to_string(),
    )
        .into_response()
}

// Turns database access on, with `{"off": false}`, or off for a number of minutes from the time the
// site believes it is, with `{"minutes": 30}`, and words for readers where `"words"` gives them, or
// moves the expected return to that many minutes from now where `"move"` is true, as an
// administrator does. A body that says neither is refused as one nothing can be written of, and
// minutes or words the switch will not take are refused with the switch's own code. Answered with
// an empty object, as that site answers.
pub(super) async fn switch_database_access(
    access: Arc<dyn DatabaseAccess>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let words = said.get("words").and_then(Value::as_str);
    let now = moment_of(&clock());
    let switched = if said.get("off") == Some(&Value::Bool(false)) {
        access.turn_on().await
    } else if let Some(minutes) = said.get("minutes").and_then(Value::as_f64) {
        if said.get("move") == Some(&Value::Bool(true)) {
            access.move_return(minutes, now, words).await
        } else {
            access.turn_off(minutes, now, words).await
        }
    } else {
        return refused("TestControl.NotWritable");
    };
    match switched {
        Ok(()) => ([(CONTENT_TYPE, "application/json; charset=utf-8")], "{}").into_response(),
        Err(failure) => match failure.downcast_ref::<DatabaseAccessRefused>() {
            Some(refusal) => refused(refusal.code().as_str()),
            None => Failed(failure).into_response(),
        },
    }
}
