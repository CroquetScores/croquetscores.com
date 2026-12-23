//! The steps of `test_control.feature`, in `test_control.steps.rs`: the clock
//! put back and read, and what the site answers; and how the control is asked, and what it
//! answers read, which every part of the steps does.

use axum::body::Bytes;
use axum::http::header::CONTENT_LENGTH;
use axum::http::{HeaderValue, Method, StatusCode};
use croquetscores_web::writing::escape::escape;
use cucumber::{World, then, when};
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use super::{Answer, NOT_THERE, THE_CLOCK, TestControlSite};

// Not asserted here: the scenario asks for the clock next, which is what its Then reads, so this
// answer is set aside unread, and what putting the clock back does is held by what the clock then
// tells.
/// Asks the control to put the clock back to the machine's.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when("the clock is put back")]
async fn the_clock_is_put_back(world: &mut TestControlSite) {
    let token = world.token();
    world.answer = Some(world.ask(Method::DELETE, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Within some seconds, since the clock goes on while the scenario runs.
/// Checks that the clock the control told reads within `seconds` seconds of `moment`.
///
/// # Panics
///
/// Where a moment in the feature cannot be read, or, as `the_clock_reads_within` does, where the
/// control did not tell the clock's time or told one further from `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the clock reads a time within {int} seconds of {string}")]
fn the_clock_reads_a_time_within_seconds_of(
    world: &mut TestControlSite,
    seconds: i64,
    moment: String,
) {
    let moment: Timestamp = moment.parse().expect("the scenario names a moment");
    the_clock_reads_within(world, seconds, moment);
}

// Within some seconds, since the clock goes on while the scenario runs; and of now as the machine
// tells it, since a clock put back is the machine's.
/// Checks that the clock the control told reads within `seconds` seconds of now.
///
/// # Panics
///
/// As `the_clock_reads_within` does: where the control did not tell the clock's time, or told one
/// further from now.
#[then(expr = "the clock reads a time within {int} seconds of now")]
fn the_clock_reads_a_time_within_seconds_of_now(world: &mut TestControlSite, seconds: i64) {
    the_clock_reads_within(world, seconds, Timestamp::now());
}

// One for both Thens, since the two differ only in the moment the clock is held to.
/// Checks that the clock the control told reads within `seconds` seconds of `moment`.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not `200 OK` telling a moment in JSON, or the
/// moment told is more than `seconds` seconds from `moment`.
fn the_clock_reads_within(world: &TestControlSite, seconds: i64, moment: Timestamp) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the clock's answer is JSON");
    let told: Timestamp = said["now"]
        .as_str()
        .expect("the clock's answer says what time it is")
        .parse()
        .expect("the clock's answer is a moment");
    assert!(
        told.duration_since(moment).abs() <= SignedDuration::from_secs(seconds),
        "The clock reads {told}, not within {seconds} seconds of {moment}."
    );
}

/// Answered as an address the site has nothing at is answered, the same in all it says, so that
/// nothing in the answer tells whoever asked that the control is there. What the site answers for
/// such an address is asked here, of the same site, as what the answer is held to.
///
/// The page for an address that is not there says which address it was, as the address its forms
/// for the theme and the language return to (`errors.rs`, `layout.rs`), so the one difference
/// allowed is that: the address the scenario asked where the page names the one it was held to, and
/// the length of the body that follows from it. Every other byte, every other header and the status
/// are the same, or the answer is not that of a page that is not there.
///
/// # Panics
///
/// Where nothing was asked of the site, no site was started, the site does not answer
/// `404 Not Found` with a page that names the address it was asked, or the answer differs from that
/// page in anything but the address and the length that follows from it.
#[then("the site answers that there is no such page")]
async fn the_site_answers_that_there_is_no_such_page(world: &mut TestControlSite) {
    let asked = world.asked.clone().expect("Nothing was asked of the site.");
    let not_there = world.ask(Method::GET, NOT_THERE, None).await;
    assert_eq!(not_there.status, StatusCode::NOT_FOUND, "{not_there:?}");
    let page = String::from_utf8(not_there.body.to_vec()).expect("the page is text");
    assert!(
        page.contains(&escape(NOT_THERE)),
        "The page for {NOT_THERE} does not name it, so what it is held to has changed: {page}"
    );
    let body = Bytes::from(page.replace(&escape(NOT_THERE), &escape(&asked)));
    let mut headers = not_there.headers;
    if headers.contains_key(CONTENT_LENGTH) {
        headers.insert(CONTENT_LENGTH, HeaderValue::from(body.len()));
    }
    let expected = Answer {
        status: not_there.status,
        headers,
        body,
    };
    assert_eq!(world.answer(), &expected);
}

/// Checks that the site's answer is `200 OK`.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK`.
#[then("the site answers that it is fine")]
fn the_site_answers_that_it_is_fine(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// Checks that the site's answer is `400 Bad Request`.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `400 Bad Request`.
#[then("the site answers that the request was wrong")]
fn the_site_answers_that_the_request_was_wrong(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{answer:?}");
}

/// The code alone, as a refusal is held to it (`AI.md` section 3), from the body the control
/// answers a refusal with.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer does not say the code `code` in JSON.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the code it answers with is {string}")]
fn the_code_it_answers_with_is(world: &mut TestControlSite, code: String) {
    let answer = world.answer();
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer says a code");
    assert_eq!(said["code"].as_str(), Some(code.as_str()), "{said}");
}

/// Checks that the site refused to start.
///
/// # Panics
///
/// Where the site started.
#[then("the site refuses to start")]
fn the_site_refuses_to_start(world: &mut TestControlSite) {
    assert!(world.refusal.is_some(), "The site started.");
}

/// By the setting's name: the refusal is read by whoever left the token in the settings, and it
/// is the setting they have to find.
///
/// # Panics
///
/// Where the site started, or its refusal does not name `TEST_CONTROL_TOKEN`.
#[then("the refusal names the token")]
fn the_refusal_names_the_token(world: &mut TestControlSite) {
    let refusal = world.refusal.as_deref().expect("The site started.");
    assert!(refusal.contains("TEST_CONTROL_TOKEN"), "{refusal}");
}

/// `path` asking about `address`, written into the query as a form's field is.
pub(super) fn with_the_address(path: &str, address: &str) -> String {
    let query: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("emailAddress", address)
        .finish();
    format!("{path}?{query}")
}

// Asked with the site's token, and asserted, since what the scenario then says is said of what
// was told.
/// Asks the control for what `path` tells, and keeps the answer.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
pub(super) async fn asked_of_the_control(world: &mut TestControlSite, path: String) {
    let token = world.token();
    let answer = world.ask(Method::GET, &path, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(path);
}

/// `path` with the field `name` of its query saying `value`, written as a form's field is.
pub(super) fn with_the_field(path: &str, name: &str, value: &str) -> String {
    format!(
        "{path}?{}",
        url::form_urlencoded::Serializer::new(String::new())
            .append_pair(name, value)
            .finish()
    )
}

/// The control asked to do what `body` says at `path`, with the site's token where it was given one
/// and with none where it was given none, as any reader would ask it. Not asserted, since a step
/// that asserts says so itself.
///
/// # Panics
///
/// Where no site was started.
pub(super) async fn controlled(world: &mut TestControlSite, path: &str, body: Value) {
    let token = world.token.clone();
    let answer = world
        .send(Method::POST, path, token.as_deref(), Some(body))
        .await;
    world.answer = Some(answer);
    world.asked = Some(path.to_owned());
}

/// What the control answered, held to have been `status`, since what the scenario goes on to do is
/// done to what was made.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `status`.
pub(super) fn answered_with(world: &TestControlSite, status: StatusCode) {
    let answer = world.answer();
    assert_eq!(answer.status, status, "{answer:?}");
}

/// The id the control told of what it made last.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer tells no id in JSON.
pub(super) fn told_id(world: &TestControlSite) -> String {
    let told: Value = serde_json::from_slice(&world.answer().body).expect("the answer as JSON");
    told["id"].as_str().expect("an id told").to_owned()
}

/// What the control's last answer told, read as JSON.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not JSON.
pub(super) fn read_whole(world: &TestControlSite) -> Value {
    serde_json::from_slice(&world.answer().body).expect("the answer as JSON")
}

/// The tournament the control made, by its id, which every call about what is in it names.
pub(super) fn the_tournament(world: &TestControlSite) -> Value {
    world.tournament.clone().map_or(Value::Null, Value::from)
}

/// The block the control added last, by its id.
pub(super) fn the_block(world: &TestControlSite) -> Value {
    world.block.clone().map_or(Value::Null, Value::from)
}

/// The player called `name`, by the id it was given in the tournament.
pub(super) fn in_the_tournament(world: &TestControlSite, name: &str) -> Value {
    world
        .players
        .get(name)
        .map_or(Value::Null, |played| Value::from(played.tournament.clone()))
}

/// The player called `name`, by the id it was given when entered in the block.
pub(super) fn in_the_block(world: &TestControlSite, name: &str) -> Value {
    world
        .players
        .get(name)
        .and_then(|played| played.entered.clone())
        .map_or(Value::Null, Value::from)
}

/// The team called `name`, by its id.
pub(super) fn the_team(world: &TestControlSite, name: &str) -> Value {
    world
        .teams
        .iter()
        .find(|(each, _)| each == name)
        .map_or(Value::Null, |(_, id)| Value::from(id.clone()))
}

/// What the runner carries out of these steps: `test_control.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/test_control/test_control.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, which is dropped once its scenario is over,
                // whether it passed or not.
                let writer = TestControlSite::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(built) = world.and_then(|world| world.built.take()) {
                                built.discard().await;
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
