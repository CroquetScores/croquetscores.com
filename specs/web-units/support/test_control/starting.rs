//! The steps of `test_control.feature`, in `test_control.steps.rs`: the site
//! started with a token or without one, the clock set, the test locale, and what the site is
//! told to forget.

use crate::application;
use application::{Built, start_over};
use axum::body::Body;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::{Method, Request, StatusCode};
use cucumber::{given, then, when};
use serde_json::json;

use super::control_of_answers::with_the_address;
use super::{FAILED_SIGN_INS, THE_CLOCK, THE_RESET, TestControlSite};

// Given what the site's pages, its API and its admin send and ask when it is stood up, as the site
// is given them, since a scenario that asks for a page has asked the control for something first,
// and nothing can be registered once the site is served.
/// Stands the site up over a database of the scenario's own, given no token, and gives it its
/// operations.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site cannot be built over it or given its
/// operations.
#[given("a site given no token")]
async fn a_site_given_no_token(world: &mut TestControlSite) {
    let mut built = Built::stand_up_as_the_site().await;
    built.give_the_site_its_operations();
    world.built = Some(built);
}

/// Stands the site up over a database of the scenario's own, given the token `token`, and gives it
/// its operations.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site cannot be built over it, given what
/// the control makes accounts and tournaments with, or given its operations.
#[given(expr = "a site given the token {string}")]
async fn a_site_given_the_token(world: &mut TestControlSite, token: String) {
    let mut built = Built::stand_up_as_the_site_given_the_token(&token).await;
    built.give_the_site_its_operations();
    world.built = Some(built);
    world.token = Some(token);
}

#[given(expr = "a token {string}")]
fn a_token(world: &mut TestControlSite, token: String) {
    world.token = Some(token);
}

// Named, and on a server nobody runs, since what the site is to refuse is the name, before it
// connects to anything. The name is written into the address as it is, so it has to be a plain
// one: a slash, a question mark or a hash in it would make the address name another database.
/// Keeps the address of a database called `name`, on a server nobody runs.
///
/// # Panics
///
/// Where `name` has anything in it but letters, digits and underscores.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a database called {string}")]
fn a_database_called(world: &mut TestControlSite, name: String) {
    assert!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "A database called {name:?} cannot be written into an address as it is."
    );
    world.database_url = Some(format!("postgres://nobody@localhost:5432/{name}"));
}

/// Starts the site over the database the scenario called, given the token, and keeps what it was
/// refused with.
///
/// # Panics
///
/// Where no database was called anything or no token was given, or, as `start_over` says, where the
/// settings are taken and the site still cannot be built.
#[when("the site is started over that database")]
fn the_site_is_started_over_that_database(world: &mut TestControlSite) {
    let database_url = world
        .database_url
        .as_deref()
        .expect("No database was called anything.");
    let token = world.token.as_deref().expect("No token was given.");
    world.refusal = start_over(database_url, token).err();
}

/// Asks the control for the time the site believes it is, with the token `token`.
///
/// # Panics
///
/// Where no site was started, or `token` cannot be written in a header.
#[when(expr = "the clock is asked for with the token {string}")]
async fn the_clock_is_asked_for_with_the_token(world: &mut TestControlSite, token: String) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

/// Asks the control for the time the site believes it is, with no token.
///
/// # Panics
///
/// Where no site was started.
#[when("the clock is asked for with no token")]
async fn the_clock_is_asked_for_with_no_token(world: &mut TestControlSite) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, None).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Where the time is part of what a scenario starts from, it is seen to have been set, since a
// scenario that went on from a clock that was never set would say nothing of it: one that has it
// put back would pass whether or not it was.
/// Has the control set the clock to `moment`, and checks that it was set.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `204 No Content`.
#[given(expr = "the clock is set to {string}")]
async fn the_clock_has_been_set_to(world: &mut TestControlSite, moment: String) {
    the_clock_is_set_to(world, moment).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
}

// Not asserted here, since what the site answers a time it cannot set is for a scenario's own Then.
/// Asks the control to set the clock to `moment`.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "the clock is set to {string}")]
async fn the_clock_is_set_to(world: &mut TestControlSite, moment: String) {
    let token = world.token();
    let body = json!({ "now": moment });
    world.answer = Some(
        world
            .send(Method::POST, THE_CLOCK, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(THE_CLOCK.to_owned());
}

// Asked as a browser that reads `language` first asks for it, and asserted, since a page that was
// not served would be in no language at all.
/// Asks for the home page as a browser that reads `language` first asks for it.
///
/// # Panics
///
/// Where no site was started, `language` cannot be written in a header, or the site's answer is not
/// `200 OK`.
#[when(expr = "the home page is asked for in {string}")]
async fn the_home_page_is_asked_for_in(world: &mut TestControlSite, language: String) {
    world.built().serve_the_public_pages();
    let request = Request::builder()
        .method(Method::GET)
        .uri("/")
        .header(ACCEPT_LANGUAGE, language)
        .body(Body::empty())
        .expect("a request");
    let answer = world.asked_as_a_reader(request).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some("/".to_owned());
}

// The page's own element names the language it is in, which is where a page says it is in the test
// locale.
/// Checks that the page's `html` element says the page is in the test locale.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not a page with an `html` element that is
/// closed and says it is in the test locale.
#[then("the page is in the test locale")]
fn the_page_is_in_the_test_locale(world: &mut TestControlSite) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    let opened = page.find("<html").expect("a page");
    let tag = &page[opened..opened + page[opened..].find('>').expect("the tag closed")];
    assert!(tag.contains(r#"lang="en-XA""#), "{tag}");
}

/// Checks that the page nowhere says it is in the test locale.
///
/// # Panics
///
/// Where nothing was asked of the site, or the page says it is in the test locale.
#[then("the page is not in the test locale")]
fn the_page_is_not_in_the_test_locale(world: &mut TestControlSite) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    assert!(!page.contains(r#"lang="en-XA""#), "{page}");
}

// Written straight into the site's database, since what is said is that it is forgotten, and not
// how it came to be kept.
/// Writes a failed sign in straight into the site's database.
///
/// # Panics
///
/// Where no site was started, or the database does not take the row.
#[given("the site has kept a failed sign in")]
async fn the_site_has_kept_a_failed_sign_in(world: &mut TestControlSite) {
    sqlx::query(
        "insert into failed_sign_ins (email_address, ip_address, failed_at) \
         values ('a@example.com', '127.0.0.1', now())",
    )
    .execute(&world.built().application().pool)
    .await
    .expect("a failed sign in kept");
}

// The help's search index is said to be made by its state having a row, since the pages it was
// made from are what a scenario of the help itself is about.
/// Writes a row of the help's search state straight into the site's database, as a help made
/// searchable has.
///
/// # Panics
///
/// Where no site was started, or the database does not take the row.
#[given("the site has made the help searchable")]
async fn the_site_has_made_the_help_searchable(world: &mut TestControlSite) {
    sqlx::query(
        "insert into help_search_state (fingerprint, page_count) \
         values ('made by the scenario', 1) on conflict do nothing",
    )
    .execute(&world.built().application().pool)
    .await
    .expect("the help made searchable");
}

// Asserted here, since a scenario of it goes on to ask what is left, and a reset that did not
// happen would leave it asking about nothing.
/// Tells the control to forget what the site kept, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `204 No Content`.
#[when("the site is told to forget what it kept")]
async fn the_site_is_told_to_forget_what_it_kept(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::POST, THE_RESET, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(THE_RESET.to_owned());
}

/// How many rows the table `table`, one of those named in these steps, holds.
///
/// # Panics
///
/// Where no site was started, or the rows of `table` cannot be counted, as where there is no such
/// table.
pub(super) async fn kept_in(world: &mut TestControlSite, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select count(*) from {table}")))
        .fetch_one(&world.built().application().pool)
        .await
        .expect("the rows counted")
}

// Not asserted here, since a When only acts (AI.md section 2), and a
// saying that was refused leaves the count that follows it short.
/// Tells the control that `times` failures to sign in as `address` happened `minutes` minutes ago.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "{int} failures to sign in as {string} are said to have happened {int} minutes ago")]
async fn failures_to_sign_in_are_said_to_have_happened(
    world: &mut TestControlSite,
    times: u32,
    address: String,
    minutes: i64,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address, "times": times, "minutesAgo": minutes });
    world.answer = Some(
        world
            .send(Method::POST, FAILED_SIGN_INS, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(FAILED_SIGN_INS.to_owned());
}

// With the token of a site given one, and with none where the site was given none, since a site
// given none is asked as any reader would ask it. The address is written into the query as a
// form's field is.
/// Asks the control how many times signing in as `address` failed.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the failures to sign in as {string} are counted")]
async fn the_failures_to_sign_in_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(FAILED_SIGN_INS, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}
