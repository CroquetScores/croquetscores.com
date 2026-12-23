//! The steps of `site_fit_for_production.feature`: the site program, started as a deployment
//! starts it, sending its email queue and limiting the pages an address asks for. The site is
//! asked with plain requests, since what is read is what it answers and what it keeps, and never
//! how a browser draws it.
use std::time::{Duration, Instant, SystemTime};

use cucumber::{given, then, when};

use crate::support::asking::plain_requests::{PlainMethod, Plainly, answered_of, ask_plainly};
use crate::support::running::control::{all_emails, emails_for};
use crate::support::running::site::{emails_written_since, site_told, site_with_no_test_control};
use crate::support::world::WebWorld;

const REGISTER_PATH: &str = "/account/register";

// An address of the range kept for documentation, which no reader has, so that it is counted
// apart from 127.0.0.1, where every request of the run comes from. The run's sites believe what
// 127.0.0.1 says a request was forwarded for, as they would a proxy in front of them.
const ONE_ADDRESS: &str = "203.0.113.7";

// When the scenario's site with no test control was started, by the machine's clock, which is the
// clock the files it writes are dated by.
struct StartedAt(SystemTime);

// Sending the email queue -------------------------------------------------------------------------

#[given("a site with no test control")]
async fn a_site_with_no_test_control(world: &mut WebWorld) {
    let started_at = SystemTime::now();
    world.base_url = site_with_no_test_control().await;
    world.keep(StartedAt(started_at));
}

// Sent as the page's form sends it, agreeing to the terms of use. The token is one the script
// would have filled in: a site with no reCAPTCHA keys takes every reader for a person, and the
// control's stand-in on a site with the control does unless it is told otherwise.
#[given(expr = "{string} has registered on the register page")]
async fn has_registered_on_the_register_page(world: &mut WebWorld, address: String) {
    let form = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs([
            ("emailAddress", address.as_str()),
            ("recaptchaToken", "a token reCAPTCHA's script filled in"),
            ("termsOfUse", "on"),
        ])
        .finish();
    ask_plainly(
        world,
        REGISTER_PATH,
        Plainly {
            method: PlainMethod::Post,
            body: Some(form),
            form: true,
        },
    )
    .await;
    let answered = answered_of(world);
    assert_eq!(answered.status, 303, "{}", answered.body);
}

// Time that passes for the site as it does for anybody: the sending of the queue counts its 10
// seconds by the time of the machine, which no control can move.
#[when(expr = "{int} seconds pass")]
async fn seconds_pass(_world: &mut WebWorld, seconds: u64) {
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}

fn started_at(world: &WebWorld) -> SystemTime {
    world
        .kept::<StartedAt>()
        .expect("The scenario started no site with no test control.")
        .0
}

// Looked for a little while: the round due at the 10 seconds may still be writing as they end.
#[then(expr = "an email has been written to {string}")]
async fn an_email_has_been_written_to(world: &mut WebWorld, address: String) {
    let since = started_at(world);
    let until = Instant::now() + Duration::from_secs(2);
    while emails_written_since(&address, since).is_empty() {
        assert!(
            Instant::now() < until,
            "No email has been written to {address}."
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[then(expr = "no email has been written to {string}")]
async fn no_email_has_been_written_to(world: &mut WebWorld, address: String) {
    let written = emails_written_since(&address, started_at(world));
    assert!(written.is_empty(), "{written:?}");
}

// Asked of the run's site, which has the control and is over the same database as the site the
// scenario talks to.
#[then("nothing is waiting in the email queue")]
async fn nothing_is_waiting_in_the_email_queue(_world: &mut WebWorld) {
    let queued = all_emails().await;
    assert!(queued.is_empty(), "{queued:?}");
}

#[then(expr = "the email queue holds an email to {string}")]
async fn the_email_queue_holds_an_email_to(_world: &mut WebWorld, address: String) {
    assert!(
        !emails_for(&address).await.is_empty(),
        "Nothing is queued for {address}."
    );
}

// Limiting pages ----------------------------------------------------------------------------------

#[given(expr = "a site told it allows {int} page requests a minute")]
async fn a_site_told_it_allows_page_requests_a_minute(world: &mut WebWorld, allowed: u32) {
    world.base_url = site_told(&[("PAGE_REQUESTS_A_MINUTE", &allowed.to_string())])
        .await
        .base_url;
}

// Every request the scenario sends from here on says it was forwarded for the one address.
fn from_one_address(world: &mut WebWorld) {
    world
        .extra_headers
        .insert("x-forwarded-for".to_owned(), ONE_ADDRESS.to_owned());
}

async fn asked_for_times(world: &mut WebWorld, path: &str, times: u32) {
    from_one_address(world);
    for _ in 0..times {
        ask_plainly(world, path, Plainly::default()).await;
    }
}

#[given(expr = "the home page has been asked for {int} time(s) from one address")]
async fn the_home_page_has_been_asked_for_from_one_address(world: &mut WebWorld, times: u32) {
    asked_for_times(world, "/", times).await;
}

#[given(expr = "a page that is not there has been asked for {int} time(s) from one address")]
async fn a_page_that_is_not_there_has_been_asked_for_from_one_address(
    world: &mut WebWorld,
    times: u32,
) {
    asked_for_times(world, "/nothing-is-here", times).await;
}

#[when("the home page is asked for from the same address")]
async fn the_home_page_is_asked_for_from_the_same_address(world: &mut WebWorld) {
    asked_for_times(world, "/", 1).await;
}

// The reader is whoever holds the session the scenario signed in with (readers.rs), asking from
// the one address, so that it is the session and not the address that keeps them from being
// counted.
#[given(expr = "the home page has been asked for {int} time(s) by the reader")]
async fn the_home_page_has_been_asked_for_by_the_reader(world: &mut WebWorld, times: u32) {
    assert!(
        world.api_session.is_some(),
        "Nobody has signed in for the scenario."
    );
    asked_for_times(world, "/", times).await;
}

#[when("the home page is asked for by the reader")]
async fn the_home_page_is_asked_for_by_the_reader(world: &mut WebWorld) {
    the_home_page_has_been_asked_for_by_the_reader(world, 1).await;
}

#[then("the answer is that there have been too many requests")]
async fn the_answer_is_that_there_have_been_too_many_requests(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 429, "{}", answered.body);
}

#[then("the answer is the page")]
async fn the_answer_is_the_page(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
    assert!(
        answered
            .header("content-type")
            .unwrap_or_default()
            .starts_with("text/html"),
        "{:?}",
        answered.header("content-type")
    );
}
