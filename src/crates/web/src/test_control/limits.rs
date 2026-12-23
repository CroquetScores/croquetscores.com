//! The failed attempts at signing in and the askings for a way back in, written and counted by the
//! test control, so that a scenario can stand at a limit without making every request that reaches
//! it.

use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::response::Response;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::validation::Code;
use jiff::SignedDuration;
use serde_json::Value;
use sqlx::PgPool;

use super::answering::{asked_in, body_of, refused};
use crate::requests::requested_at::Clock;
use crate::serving::errors::Failed;

// Sign ins that failed, said to have happened, which the site counts against its limits on signing
// in: `{"emailAddress": "…", "times": 2, "minutesAgo": 5}` writes that many, that many minutes
// before the time the site believes it is, so that a scenario about a limit need not fail to sign
// in that many times first. They are written, straight into the table the limits read. A failure
// is counted against an account's address, in the form it is compared in, or against the address
// of the reader it came from (`"ipAddress"`), which the specs of the website alone say of the
// reader they are; whichever is not said is written as nothing.
//
// A call that does not say how many, how long ago, or against what, is refused as one nothing can
// be written of. How many and how long ago are whole numbers, and how many is not below none.
pub(super) async fn write_failed_sign_ins(
    pool: PgPool,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let text = |name: &str| said.get(name).and_then(Value::as_str);
    let (email_address, ip_address) = (text("emailAddress"), text("ipAddress"));
    let (Some(times), Some(minutes_ago)) = (
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    if email_address.is_none() && ip_address.is_none() {
        return refused("TestControl.NotWritable");
    }
    let comparable = match email_address.map(EmailAddress::new).transpose() {
        Ok(address) => address.map_or_default(|address| address.comparable()),
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let Ok(times) = i64::try_from(times) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago.checked_mul(-60).and_then(|seconds| {
        clock()
            .timestamp()
            .checked_add(SignedDuration::from_secs(seconds))
            .ok()
    }) else {
        return refused("TestControl.NotWritable");
    };
    // One statement for however many, so that a scenario that says many is not as many round trips.
    // The moment is handed over as text for Postgres to read, since sqlx is built here without the
    // types it would bind a moment as (Cargo.toml).
    let written = sqlx::query(
        "insert into failed_sign_ins (email_address, ip_address, failed_at) \
         select $1, $2, $3::timestamptz from generate_series(1, $4)",
    )
    .bind(comparable)
    .bind(ip_address.unwrap_or_default())
    .bind(at.to_string())
    .bind(times)
    .execute(&pool)
    .await;
    match written {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// Askings for a way back in, said to have been made, which the site counts against its limit on
// askings from one address: `{"ipAddress": "…", "times": 3, "minutesAgo": 5}` writes that many,
// that many minutes before the time the site believes it is, so that a scenario about the limit
// need not ask that many times first. They are written, straight into the table the limit reads, as
// the sign ins that failed are.
//
// A call that does not say from where, how many, or how long ago, is refused as one nothing can be
// written of. How many and how long ago are whole numbers, and how many is not below none, as of
// the sign ins that failed.
pub(super) async fn write_askings(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let (Some(ip_address), Some(times), Some(minutes_ago)) = (
        said.get("ipAddress").and_then(Value::as_str),
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    let Ok(times) = i64::try_from(times) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago.checked_mul(-60).and_then(|seconds| {
        clock()
            .timestamp()
            .checked_add(SignedDuration::from_secs(seconds))
            .ok()
    }) else {
        return refused("TestControl.NotWritable");
    };
    // One statement for however many, and the moment handed over as text, as the sign ins that
    // failed are written.
    let written = sqlx::query(
        "insert into password_reset_askings (ip_address, asked_at) \
         select $1, $2::timestamptz from generate_series(1, $3)",
    )
    .bind(ip_address)
    .bind(at.to_string())
    .bind(times)
    .execute(&pool)
    .await;
    match written {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// How many sign ins have failed against the address `?emailAddress=…` names, as `{"count": 2}`,
// however long ago.
pub(super) async fn count_failed_sign_ins(pool: PgPool, request: Request) -> Response {
    let named = address_asked(&request);
    let address = match EmailAddress::new(&named) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let counted: Result<i64, sqlx::Error> =
        sqlx::query_scalar("select count(*) from failed_sign_ins where email_address = $1")
            .bind(address.comparable())
            .fetch_one(&pool)
            .await;
    match counted {
        Ok(count) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": count }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// The address `?emailAddress=…` names, as a form's field is written, or nothing where it names
// none.
pub(super) fn address_asked(request: &Request) -> String {
    asked_in(request, "emailAddress")
}

// An address a scenario wrote wrongly, or did not write, which is the scenario's mistake and not
// a fault of the site's: answered as the request being wrong, with the rule it broke said beside.
pub(super) fn not_an_address(broken: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": "TestControl.NotWritable", "message": broken }).to_string(),
    )
        .into_response()
}
