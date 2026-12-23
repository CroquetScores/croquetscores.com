//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: what came of it.

use axum::http::StatusCode;
use cucumber::{World, then};
use std::sync::PoisonError;

use super::{Maintained, words};

/// Checks that the route answered that the site is unavailable.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer's status is not that the site is unavailable.
#[then(expr = "the route answers that the site is unavailable")]
fn the_route_answers_unavailable(world: &mut Maintained) {
    let answered = world.answered();
    assert_eq!(
        answered.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "The route answered {}: {}",
        answered.status,
        answered.body
    );
}

/// Checks the code of the error the answer gives.
///
/// # Panics
///
/// Where nothing has been asked for, the answer is not JSON, or it gives no error or another code
/// than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer says {string}")]
fn the_answer_says(world: &mut Maintained, code: String) {
    let answer: serde_json::Value =
        serde_json::from_str(&world.answered().body).expect("The answer is not JSON.");
    assert_eq!(answer["error"].as_str(), Some(code.as_str()));
}

/// Checks that the page says the site is down for maintenance.
///
/// # Panics
///
/// Where nothing has been asked for, English has no words for maintenance, or the page does not say
/// them.
#[then(expr = "the page says the site is down for maintenance")]
fn the_page_says_maintenance(world: &mut Maintained) {
    assert!(
        world.answered().body.contains(&words("errors.maintenance")),
        "The page does not say the site is down for maintenance."
    );
}

/// Checks that the page does not say the site is down for maintenance.
///
/// # Panics
///
/// Where nothing has been asked for, English has no words for maintenance, or the page says them.
#[then(expr = "the page does not say the site is down for maintenance")]
fn the_page_does_not_say_maintenance(world: &mut Maintained) {
    assert!(
        !world.answered().body.contains(&words("errors.maintenance")),
        "The page says the site is down for maintenance."
    );
}

/// Told by the database itself: no connection to it but the one watching has begun a query, or
/// been opened, since the watching began. What a backend is doing is known to the server the moment
/// it changes, unlike its counts, which are sent on only now and then.
///
/// # Panics
///
/// Where the database was not being watched, cannot say what it was asked, or was asked something
/// since the watching began.
#[then(expr = "the database was asked nothing")]
async fn the_database_was_asked_nothing(world: &mut Maintained) {
    let (mut connection, since) = world
        .watching
        .take()
        .expect("The database was not being watched.");
    let asked: i64 = sqlx::query_scalar(
        "select count(*) from pg_stat_activity
          where datname = current_database() and pid <> pg_backend_pid()
            and (backend_start >= $1::timestamptz or state_change >= $1::timestamptz)",
    )
    .bind(&since)
    .fetch_one(&mut connection)
    .await
    .expect("what the database was asked");
    assert_eq!(
        asked, 0,
        "{asked} connection(s) asked the database something."
    );
}

/// Checks that the database records no request as handled.
///
/// # Panics
///
/// Where the scenario has not built the application, the database cannot be reached, as
/// `ScenarioDatabase::connect` says, or cannot say what it records, or it records a request as
/// handled.
#[then(expr = "no request is recorded as handled")]
async fn no_request_is_recorded_as_handled(world: &mut Maintained) {
    let mut connection = world.built().database().connect().await;
    let handled: i64 = sqlx::query_scalar("select count(*) from handled_requests")
        .fetch_one(&mut connection)
        .await
        .expect("the handled requests");
    assert_eq!(handled, 0, "{handled} request(s) are recorded as handled.");
}

/// Checks that nothing was sent to the administrator, once what tells them has settled.
///
/// # Panics
///
/// Where an email was sent to the administrator.
#[then(expr = "no email is sent to the administrator")]
async fn no_email_is_sent(world: &mut Maintained) {
    world.outage().settled().await;
    let sent = world
        .sender
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len();
    assert_eq!(sent, 0, "{sent} email(s) were sent.");
}

/// What the runner carries out of these steps: `maintenance.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/serving/maintenance.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, which is dropped once its scenario is over,
                // whether it passed or not.
                let writer = Maintained::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(world) = world {
                                world.watching = None;
                                if let Some(built) = world.built.take() {
                                    built.discard().await;
                                }
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
