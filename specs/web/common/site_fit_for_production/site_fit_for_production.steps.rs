//! The steps of `site_fit_for_production.feature`: the Rust site program, started as a deployment
//! starts it, sending its email queue, limiting the pages an address asks for, and keeping its
//! log in the database. The site is asked with plain requests, since what is read is what it
//! answers and what it keeps, and never how a browser draws it.
use std::time::{Duration, Instant, SystemTime};

use cucumber::{given, then, when};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::Value;

use crate::support::control::{
    AccountToMake, accounts_for, all_emails, change_role, emails_for, make_account, session_for,
};
use crate::support::http::client;
use crate::support::plain_requests::{
    Answered, PlainMethod, Plainly, answered_of, ask_plainly, keep_answer,
};
use crate::support::site::{
    emails_written_since, site, site_told, site_with_no_test_control, tell_another_site_to_stop,
};
use crate::support::world::WebWorld;

const REGISTER_PATH: &str = "/account/register";

// An address of the range kept for documentation, which no reader has, so that it is counted
// apart from 127.0.0.1, where every request of the run comes from. The run's sites believe what
// 127.0.0.1 says a request was forwarded for, as they would a proxy in front of them.
const ONE_ADDRESS: &str = "203.0.113.7";

// The administrator the kept log is read as, made by the control when it is first read.
const LOG_READER: &str = "log-reader@example.com";

// When the scenario's site with no test control was started, by the machine's clock, which is the
// clock the files it writes are dated by.
struct StartedAt(SystemTime);

// When the scenario sent what it expects to be logged, by the machine's clock, which is the clock
// the log dates its lines by.
struct SentAt(Timestamp);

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

// Keeping the log ---------------------------------------------------------------------------------

// A site of the scenario's own, told nothing the run's is not, so that the scenario can tell it
// to stop.
#[given("a site told its own settings")]
async fn a_site_told_its_own_settings(world: &mut WebWorld) {
    world.base_url = site_told(&[]).await.base_url;
}

// Sent as a page of another site makes a reader's browser send it, which the site refuses and
// logs at Warn (cross_site.feature).
#[when("the register page is sent a form from another site")]
async fn the_register_page_is_sent_a_form_from_another_site(world: &mut WebWorld) {
    world.keep(SentAt(Timestamp::now()));
    let answer = client()
        .post(format!("{}{REGISTER_PATH}", world.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .header("sec-fetch-site", "cross-site")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("emailAddress=someone%40example.com&termsOfUse=on")
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{REGISTER_PATH} was not answered: {failure}"));
    let status = answer.status().as_u16();
    let headers = answer.headers().clone();
    let body = answer.text().await.unwrap_or_default();
    keep_answer(
        world,
        Answered {
            status,
            headers,
            body,
        },
    );
}

// The site keeps what it logged a second after the first line of a batch, and a moment more for
// the batch to reach the database.
#[when("the site has had a second to keep its log")]
async fn the_site_has_had_a_second_to_keep_its_log(_world: &mut WebWorld) {
    tokio::time::sleep(Duration::from_millis(1500)).await;
}

// As a host stops a deployed site, which then has no second to wait: what it logged is kept on
// the way out or not at all. What is read afterwards is read through the run's site.
#[when("the site is told to stop")]
async fn the_site_is_told_to_stop(world: &mut WebWorld) {
    tell_another_site_to_stop().await;
    world.base_url = site().await.base_url;
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeptEntry {
    written_at: String,
    message: String,
    details: Value,
}

#[derive(Deserialize)]
struct KeptEntries {
    entries: Vec<KeptEntry>,
}

// The log kept in the database, newest first, as an administrator reads it through the site's
// API: the only way the site gives it to anybody.
async fn kept_log() -> Vec<KeptEntry> {
    if accounts_for(LOG_READER).await == 0 {
        make_account(&AccountToMake {
            email_address: LOG_READER.to_owned(),
            ..AccountToMake::default()
        })
        .await;
        change_role(LOG_READER, "administrator", false).await;
    }
    let session = session_for(LOG_READER).await;
    let answer = client()
        .get(format!("{}/api/site/logs", site().await.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .header("cookie", format!("session={session}"))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The log was not answered: {failure}"));
    let status = answer.status().as_u16();
    let body = answer.text().await.unwrap_or_default();
    assert_eq!(status, 200, "{body}");
    serde_json::from_str::<KeptEntries>(&body)
        .unwrap_or_else(|failure| panic!("{body} is not the log ({failure})"))
        .entries
}

// Only what was written once the scenario sent what it expects logged, where it sent anything:
// a line the last scenario's site wrote may reach the database after the site forgot, and would
// otherwise be taken for this one's.
fn written_since_sent(world: &WebWorld, entries: Vec<KeptEntry>) -> Vec<KeptEntry> {
    let Some(SentAt(sent_at)) = world.kept::<SentAt>() else {
        return entries;
    };
    // Read to the millisecond, as the log writes it, so that a line written in the millisecond
    // the scenario sent is not taken for one before it.
    let sent_at = Timestamp::from_millisecond(sent_at.as_millisecond())
        .expect("a moment the machine's clock read");
    entries
        .into_iter()
        .filter(|entry| {
            entry
                .written_at
                .parse::<Timestamp>()
                .is_ok_and(|written_at| written_at >= sent_at)
        })
        .collect()
}

// What has been kept since the scenario sent what it expects logged, looked for a little while
// until `found` says it is there, since keeping is done a batch at a time and a moment late, and
// answered as it then stands.
async fn kept_once(world: &WebWorld, found: impl Fn(&[KeptEntry]) -> bool) -> Vec<KeptEntry> {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        let kept = written_since_sent(world, kept_log().await);
        if found(&kept) || Instant::now() >= until {
            return kept;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

fn says(entries: &[KeptEntry], message: &str) -> bool {
    entries.iter().any(|entry| entry.message == message)
}

#[then(expr = "the log kept in the database has an entry {string}")]
async fn the_log_kept_in_the_database_has_an_entry(world: &mut WebWorld, message: String) {
    let kept = kept_once(world, |kept| says(kept, &message)).await;
    assert!(says(&kept, &message), "{message} is not kept: {kept:?}");
}

#[then(expr = "the log kept in the database has no entry {string}")]
async fn the_log_kept_in_the_database_has_no_entry(_world: &mut WebWorld, message: String) {
    let kept = kept_log().await;
    assert!(!says(&kept, &message), "{message} is kept: {kept:?}");
}

// The code is where the site writes a failure's: under `err`, beside what else it says of the
// failure (errors.rs).
#[then(expr = "the newest entry kept carries the code {string}")]
async fn the_newest_entry_kept_carries_the_code(world: &mut WebWorld, code: String) {
    let kept = kept_once(world, |kept| !kept.is_empty()).await;
    let newest = kept.first().expect("Nothing is kept.");
    assert_eq!(
        newest.details.pointer("/err/code"),
        Some(&Value::String(code)),
        "{newest:?}"
    );
}
