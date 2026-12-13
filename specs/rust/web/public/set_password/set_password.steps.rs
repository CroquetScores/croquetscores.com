//! The set password page, in a real browser: asking for a link to set a password on an account
//! with no password, and following the link that arrives. The TypeScript steps are
//! `specs/web/public/set-password/setPassword.steps.ts`.
use std::collections::HashMap;

use cucumber::{given, then, when};
use playwright_rs::protocol::FetchOptions;
use url::Url;

use crate::support::answers::{open_and_keep_the_answer, post_and_keep_the_answer};
use crate::support::control::{QueuedEmail, emails_for};
use crate::support::languages::unmarked;
use crate::support::site::logged_since;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const SET_PASSWORD: &str = "/account/set-password";
const DIALOG: &str = "section.dialog";

// Opening it ---------------------------------------------------------------------------------

async fn open(world: &mut WebWorld) {
    open_and_keep_the_answer(world, SET_PASSWORD).await;
}

#[given("the set password page is open")]
async fn the_set_password_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the set password page is opened")]
async fn the_set_password_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[when("the set password page is opened with scripting off")]
async fn the_set_password_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

// Whatever it is posted, since what is posted is not what is being asked about: only whether
// there is a page there to take it.
#[when("the set password page is posted to")]
async fn the_set_password_page_is_posted_to(world: &mut WebWorld) {
    post_and_keep_the_answer(world, SET_PASSWORD, &[]).await;
}

#[then("the set password page is shown")]
async fn the_set_password_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), SET_PASSWORD);
    let title = unmarked(
        &world
            .page()
            .locator(format!("{DIALOG} .dialog-title"))
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The title could not be read: {failure}"))
            .unwrap_or_default(),
    );
    assert_eq!(title.trim(), words_for("setPassword.title"));
}

#[then(expr = "the page says a link will be sent to {string}")]
async fn the_page_says_a_link_will_be_sent_to(world: &mut WebWorld, address: String) {
    let said = world
        .page()
        .locator(format!("{DIALOG} .notice"))
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The notice could not be read: {failure}"));
    assert!(
        said.as_deref().unwrap_or_default().contains(&address),
        "The page says {said:?}."
    );
}

// Asking -------------------------------------------------------------------------------------

/// Where the scenario's form sends what it holds, so that a second asking is the same one again.
struct DrawnWith(String);

async fn ask(world: &mut WebWorld) {
    let action = world
        .page()
        .locator(format!("{DIALOG} form"))
        .get_attribute("action")
        .await
        .unwrap_or_else(|failure| panic!("The form could not be read: {failure}"))
        .unwrap_or_default();
    world.keep(DrawnWith(action));
    let page = world.page();
    page.locator(format!(r#"{DIALOG} button[type="submit"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("the reader asks for a link to set a password")]
async fn the_reader_asks_for_a_link_to_set_a_password(world: &mut WebWorld) {
    ask(world).await;
}

#[given("the reader has asked for a link to set a password")]
async fn the_reader_has_asked_for_a_link_to_set_a_password(world: &mut WebWorld) {
    ask(world).await;
}

// The form as it was shown, sent again: what pressing it a second time does, and it carries the
// request id it did. Sent from the scenario and not pressed after going back, because a browser
// sent back to the page may draw it again with an id of its own, and what is asked is what the
// site does with the one it was given. Sent with the browser's own request context, which carries
// its session as the page's request does in TypeScript.
#[when("the reader goes back and asks for a link to set a password again")]
async fn the_reader_goes_back_and_asks_for_a_link_to_set_a_password_again(world: &mut WebWorld) {
    let DrawnWith(action) = world
        .kept::<DrawnWith>()
        .expect("Nothing has been asked for.");
    let mut options = FetchOptions::builder()
        .headers(HashMap::from([(
            "sec-fetch-site".to_owned(),
            "same-origin".to_owned(),
        )]))
        .build();
    options.max_redirects = Some(0);
    let answer = world
        .context()
        .request()
        .await
        .expect("the browser's request context")
        .post(&format!("{}{action}", world.base_url), options)
        .await
        .unwrap_or_else(|failure| panic!("{action} was not answered: {failure}"));
    assert!(
        answer.status() < 500,
        "It was answered {}.",
        answer.status()
    );
}

// What was sent ------------------------------------------------------------------------------

async fn set_password_emails_to(address: &str) -> Vec<QueuedEmail> {
    emails_for(address)
        .await
        .into_iter()
        .filter(|email| !email.given_up && email.kind == "Email.SetPassword")
        .collect()
}

#[then(expr = "{string} is sent a link to set a password")]
async fn is_sent_a_link_to_set_a_password(_world: &mut WebWorld, address: String) {
    let sent = set_password_emails_to(&address).await;
    assert!(
        !sent.is_empty(),
        "No link to set a password went to {address}."
    );
}

#[then(expr = "one link to set a password has been sent to {string}")]
async fn one_link_to_set_a_password_has_been_sent_to(_world: &mut WebWorld, address: String) {
    let sent = set_password_emails_to(&address).await;
    assert_eq!(sent.len(), 1, "{} links were sent.", sent.len());
}

// Followed at the scenario's own site, where the email's link names the site's address.
#[given(expr = "the link sent to {string} is followed")]
#[when(expr = "the link sent to {string} is followed")]
async fn the_link_sent_to_is_followed(world: &mut WebWorld, address: String) {
    let sent = set_password_emails_to(&address).await;
    let link = sent
        .last()
        .and_then(|last| last.link.clone())
        .expect("No link to set a password was sent.");
    let followed = Url::parse(&link).unwrap_or_else(|_| panic!("{link} is no address."));
    let query = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    world.link_in_hand = Some(link.clone());
    world
        .page()
        .goto(
            &format!("{}{}{query}", world.base_url, followed.path()),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The link would not open: {failure}"));
}

// What the log holds of a link ---------------------------------------------------------------

/// The link that was followed, which a step about it reads.
fn link_followed(world: &WebWorld) -> Url {
    let link = world
        .link_in_hand
        .as_deref()
        .expect("No link was followed.");
    Url::parse(link).unwrap_or_else(|_| panic!("{link} is no address."))
}

/// What the log says of each request: the address it was made to.
fn addresses_logged(world: &WebWorld) -> Vec<String> {
    logged_since(world.log_from)
        .iter()
        .filter_map(|line| {
            let read: serde_json::Value = serde_json::from_str(line).ok()?;
            read.pointer("/req/url")?.as_str().map(str::to_owned)
        })
        .collect()
}

// The signature on its own, the part after the last full stop, since that is what lets whoever
// holds the link act, and a log that kept only it would hold what matters as much as one that
// kept the whole link.
#[then("the log does not hold the link that was followed")]
async fn the_log_does_not_hold_the_link_that_was_followed(world: &mut WebWorld) {
    let carried = link_followed(world)
        .query_pairs()
        .find(|(name, _)| name == "link")
        .map_or_else(String::new, |(_, value)| value.into_owned());
    let signature = carried
        .rfind('.')
        .map_or(carried.as_str(), |at| &carried[at + 1..]);
    assert!(
        !signature.is_empty(),
        "The link followed carries no signature."
    );
    assert!(
        !logged_since(world.log_from).concat().contains(signature),
        "The log holds the link's signature."
    );
}

// So that the link is not left out by leaving out the whole address, which would pass the step
// above.
#[then("the log says the page the link opens was asked for")]
async fn the_log_says_the_page_the_link_opens_was_asked_for(world: &mut WebWorld) {
    let page = link_followed(world).path().to_owned();
    assert!(
        addresses_logged(world)
            .iter()
            .any(|url| url.starts_with(&format!("{page}?"))),
        "No request for {page} is logged."
    );
}

#[then("the page the link opens is logged with the link taken out")]
async fn the_page_the_link_opens_is_logged_with_the_link_taken_out(world: &mut WebWorld) {
    let page = link_followed(world).path().to_owned();
    assert!(
        addresses_logged(world)
            .iter()
            .any(|url| url.starts_with(&format!("{page}?")) && url.contains("link=[removed]")),
        "{page} is not logged with its link taken out."
    );
}
