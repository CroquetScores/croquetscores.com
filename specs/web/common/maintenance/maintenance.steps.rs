//! The steps of `maintenance.feature`: the site while its database access is turned off for
//! maintenance. Asked with a plain request, since what is read is what the site sends and not how
//! a browser draws it; the switch itself is turned by the steps of
//! `support/running/database_access.rs`.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::support::asking::plain_requests::{Plainly, answered_of, ask_plainly, json_of};
use crate::support::running::control::{AccountToMake, make_account, session_for};
use crate::support::world::WebWorld;

// Said literally, so that a changed wording fails the scenarios that say it.
const DOWN: &str = "The site is down for maintenance.";
const LONGER: &str = "It is taking longer than expected and will be back soon.";

/// Asks the site for `path` with a plain GET, as the reader would.
async fn asked(world: &mut WebWorld, path: &str) {
    ask_plainly(world, path, Plainly::default()).await;
}

#[given(expr = "the reader holds a session as {string}")]
async fn the_reader_holds_a_session_as(world: &mut WebWorld, address: String) {
    if !world.account_names.contains_key(&address) {
        make_account(&AccountToMake {
            email_address: address.clone(),
            ..AccountToMake::default()
        })
        .await;
        world
            .account_names
            .insert(address.clone(), "Sam Someone".to_owned());
    }
    world.api_session = Some(session_for(&address).await);
}

#[when("the sign in page is requested")]
async fn the_sign_in_page_is_requested(world: &mut WebWorld) {
    asked(world, "/account/sign-in").await;
}

#[when("the status of database access is requested")]
async fn the_status_of_database_access_is_requested(world: &mut WebWorld) {
    asked(world, "/api/site/database-access").await;
}

#[when("the site's stylesheet is asked for")]
async fn the_sites_stylesheet_is_asked_for(world: &mut WebWorld) {
    // Found as a reader's browser would find it: in the page's own markup.
    asked(world, "/").await;
    let href = regex::Regex::new(r#"href="(/assets/[^"]+\.css)""#)
        .expect("the pattern")
        .captures(&answered_of(world).body)
        .map(|found| found[1].to_owned())
        .expect("The page names no stylesheet.");
    asked(world, &href).await;
}

#[when("the site's health check is asked for")]
async fn the_sites_health_check_is_asked_for(world: &mut WebWorld) {
    asked(world, "/api/site/health").await;
}

// What the page says ------------------------------------------------------------------------------

#[then("the page says the site is down for maintenance")]
async fn the_page_says_the_site_is_down_for_maintenance(world: &mut WebWorld) {
    assert!(
        answered_of(world).body.contains(DOWN),
        "{}",
        answered_of(world).body
    );
}

#[then("the page does not say the site is down for maintenance")]
async fn the_page_does_not_say_the_site_is_down_for_maintenance(world: &mut WebWorld) {
    assert!(
        !answered_of(world).body.contains(DOWN),
        "{}",
        answered_of(world).body
    );
}

#[then(expr = "the page tells the reader {string}")]
async fn the_page_tells_the_reader(world: &mut WebWorld, said: String) {
    assert!(
        answered_of(world).body.contains(&said),
        "{}",
        answered_of(world).body
    );
}

#[then(expr = "the page does not hold the markup {string}")]
async fn the_page_does_not_hold_the_markup(world: &mut WebWorld, markup: String) {
    assert!(
        !answered_of(world).body.contains(&markup),
        "{}",
        answered_of(world).body
    );
}

#[then(regex = r"^the page says the site is expected back in (\d+) minutes$")]
async fn the_page_says_the_site_is_expected_back_in_minutes(world: &mut WebWorld, minutes: u32) {
    let body = &answered_of(world).body;
    let said = regex::Regex::new(r"It is expected back in[^<]*|It is taking longer[^<]*")
        .expect("the pattern")
        .find(body)
        .map(|found| found.as_str());
    assert_eq!(
        said,
        Some(format!("It is expected back in {minutes} minutes.").as_str())
    );
}

#[then(regex = r"^the page says the site is expected back in (\d+) minute$")]
async fn the_page_says_the_site_is_expected_back_in_minute(world: &mut WebWorld, minutes: u32) {
    assert_eq!(minutes, 1);
    assert!(
        answered_of(world)
            .body
            .contains("It is expected back in 1 minute."),
        "{}",
        answered_of(world).body
    );
}

#[then("the page says it is taking longer than expected")]
async fn the_page_says_it_is_taking_longer_than_expected(world: &mut WebWorld) {
    assert!(
        answered_of(world).body.contains(LONGER),
        "{}",
        answered_of(world).body
    );
}

#[then("the page does not say how many minutes are expected")]
async fn the_page_does_not_say_how_many_minutes_are_expected(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(
        !body.contains("It is expected back in 1 minute.")
            && !regex::Regex::new(r"expected back in \d+ minutes")
                .expect("the pattern")
                .is_match(body),
        "{body}"
    );
}

#[then("the page has the site's header and footer")]
async fn the_page_has_the_sites_header_and_footer(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(body.contains(r#"class="site-bar""#), "{body}");
    assert!(body.contains(r#"class="site-footer""#), "{body}");
}

// What a program is told --------------------------------------------------------------------------

#[then(expr = "the answer says to wait {int} seconds before asking again")]
async fn the_answer_says_to_wait_seconds_before_asking_again(world: &mut WebWorld, seconds: u32) {
    assert_eq!(
        answered_of(world).header("retry-after"),
        Some(seconds.to_string().as_str())
    );
}

#[then(expr = "the answer says {int} minutes are expected")]
async fn the_answer_says_minutes_are_expected(world: &mut WebWorld, minutes: u32) {
    let said = json_of(world);
    assert_eq!(said.get("minutes"), Some(&json!(minutes)), "{said}");
}

#[then(expr = "the answer says the words are {string}")]
async fn the_answer_says_the_words_are(world: &mut WebWorld, words: String) {
    let said = json_of(world);
    assert_eq!(said.get("words"), Some(&Value::String(words)), "{said}");
}

#[then("the route answers with the status of database access")]
async fn the_route_answers_with_the_status_of_database_access(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
    let said = json_of(world);
    assert_eq!(said.get("off"), Some(&Value::Bool(true)), "{said}");
}

#[then("the stylesheet is served")]
async fn the_stylesheet_is_served(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200);
    let kind = answered.header("content-type").unwrap_or_default();
    assert!(kind.contains("text/css"), "{kind}");
}

#[then("the health check says the site is well")]
async fn the_health_check_says_the_site_is_well(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
    let said = json_of(world);
    assert_eq!(said.get("status"), Some(&json!("ok")), "{said}");
}
