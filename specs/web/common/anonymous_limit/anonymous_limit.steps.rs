//! The steps of `anonymous_limit.feature`: how often the routes of the site's own API that answer
//! with no session may be asked, read from what each asking is answered with.
use cucumber::{given, then, when};
use serde_json::json;

use crate::support::control::{AccountToMake, make_account, session_for};
use crate::support::http::client;
use crate::support::world::WebWorld;

const ADVANTAGE_OFFERED: &str = "/api/site/advantage-golf-croquet";
const HEALTH_CHECK: &str = "/api/site/health";
const HELP_SEARCH: &str = "/api/site/help/search";

/// Who the askings are made by, and what each was answered with, in order.
#[derive(Debug, Default)]
struct Askings {
    /// The cookie of the reader's session, where they are signed in.
    session: Option<String>,
    /// The address the askings say they were forwarded from, where they say one.
    forwarded_from: Option<String>,
    /// What each asking was answered with: its status and its `Retry-After`, where it had one.
    answered: Vec<(u16, Option<String>)>,
}

#[given("the askings are made by a reader who is signed in")]
async fn the_askings_are_made_by_a_reader_who_is_signed_in(world: &mut WebWorld) {
    let email_address = "advantage-asker@example.com";
    make_account(&AccountToMake {
        email_address: email_address.to_owned(),
        ..AccountToMake::default()
    })
    .await;
    world.kept_mut::<Askings>().session = Some(session_for(email_address).await);
}

#[given(expr = "the askings say they were forwarded from {string}")]
async fn the_askings_say_they_were_forwarded_from(world: &mut WebWorld, ip_address: String) {
    world.kept_mut::<Askings>().forwarded_from = Some(ip_address);
}

// Each asking is sent once the last is answered, so that the count is of askings the site has
// seen, in the order they were made.
async fn ask(world: &mut WebWorld, path: &str, body: Option<String>, times: usize) {
    let address = format!("{}{path}", world.base_url);
    for _ in 0..times {
        let askings = world.kept_mut::<Askings>();
        let mut request = match &body {
            Some(body) => client()
                .post(&address)
                .header("content-type", "application/json")
                .body(body.clone()),
            None => client().get(&address),
        };
        if let Some(session) = &askings.session {
            request = request.header("cookie", format!("session={session}"));
        }
        if let Some(forwarded_from) = &askings.forwarded_from {
            request = request.header("x-forwarded-for", forwarded_from);
        }
        let answer = request
            .send()
            .await
            .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
        let retry_after = answer
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        askings
            .answered
            .push((answer.status().as_u16(), retry_after));
    }
}

#[given(expr = "whether Advantage is offered is asked {int} times")]
#[when(expr = "whether Advantage is offered is asked {int} times")]
async fn whether_advantage_is_offered_is_asked_times(world: &mut WebWorld, times: usize) {
    ask(world, ADVANTAGE_OFFERED, None, times).await;
}

#[when("whether Advantage is offered is asked once")]
async fn whether_advantage_is_offered_is_asked_once(world: &mut WebWorld) {
    ask(world, ADVANTAGE_OFFERED, None, 1).await;
}

#[when(expr = "the help is asked a question {int} times")]
async fn the_help_is_asked_a_question_times(world: &mut WebWorld, times: usize) {
    let body = json!({ "query": "player" }).to_string();
    ask(world, HELP_SEARCH, Some(body), times).await;
}

#[when(expr = "the health check is asked {int} times")]
async fn the_health_check_is_asked_times(world: &mut WebWorld, times: usize) {
    ask(world, HEALTH_CHECK, None, times).await;
}

fn last_answered(world: &WebWorld) -> (u16, Option<String>) {
    world
        .kept::<Askings>()
        .and_then(|askings| askings.answered.last())
        .cloned()
        .expect("Nothing was asked.")
}

#[then("the last asking is answered")]
async fn the_last_asking_is_answered(world: &mut WebWorld) {
    assert_eq!(last_answered(world).0, 200);
}

#[then("the last asking is told to wait")]
async fn the_last_asking_is_told_to_wait(world: &mut WebWorld) {
    assert_eq!(last_answered(world).0, 429);
}

// In whole seconds, and no more than the minute the count is kept for.
#[then("the last asking says how many seconds to wait")]
async fn the_last_asking_says_how_many_seconds_to_wait(world: &mut WebWorld) {
    let retry_after = last_answered(world)
        .1
        .expect("The last asking was not told how long to wait.");
    let seconds: u64 = retry_after
        .parse()
        .unwrap_or_else(|_| panic!("{retry_after} is not a number of seconds."));
    assert!(
        (1..=60).contains(&seconds),
        "{seconds} seconds is not within the minute."
    );
}

#[then("no asking was told to wait")]
async fn no_asking_was_told_to_wait(world: &mut WebWorld) {
    let askings = world.kept::<Askings>().expect("Nothing was asked.");
    let told_to_wait = askings
        .answered
        .iter()
        .filter(|(status, _)| *status == 429)
        .count();
    assert_eq!(told_to_wait, 0, "{told_to_wait} askings were told to wait.");
}
