//! A reader signed in having their account forgotten, in a real browser: asking from the page,
//! following the link that arrives, and pressing the button it shows. The TypeScript steps are
//! `specs/web/public/forget-account/forgetAccount.steps.ts`.
use cucumber::{given, then, when};
use url::Url;

use crate::support::control::{
    QueuedEmail, ask_to_forget, details_of_account, emails_for, sessions_of_id,
};
use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const FORGET_ACCOUNT: &str = "/account/forget-account";
const DIALOG: &str = "section.dialog";

async fn content_of(world: &WebWorld) -> String {
    unmarked(
        &world
            .page()
            .locator("main")
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
            .unwrap_or_default(),
    )
}

async fn queued_for(address: &str) -> Vec<QueuedEmail> {
    emails_for(address)
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect()
}

async fn to_confirm_forgetting(address: &str) -> Vec<QueuedEmail> {
    queued_for(address)
        .await
        .into_iter()
        .filter(|email| email.kind == "Email.ConfirmForgetting")
        .collect()
}

// Opening it ---------------------------------------------------------------------------------

async fn open(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{FORGET_ACCOUNT}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{FORGET_ACCOUNT} would not open: {failure}"));
}

#[given("the forget account page is open")]
async fn the_forget_account_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the forget account page is opened")]
async fn the_forget_account_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

#[then("the forget account page is shown")]
async fn the_forget_account_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), FORGET_ACCOUNT);
    let heading = world
        .page()
        .locator("main h1")
        .text_content()
        .await
        .expect("the heading read")
        .unwrap_or_default();
    assert_eq!(unmarked(&heading), words_for("forgetAccount.title"));
}

// Asking and confirming ----------------------------------------------------------------------

async fn press(world: &WebWorld) {
    world
        .page()
        .locator(format!(r#"{DIALOG} button[type="submit"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("forgetting the account is asked for")]
async fn forgetting_the_account_is_asked_for(world: &mut WebWorld) {
    press(world).await;
}

#[given("forgetting is confirmed")]
#[when("forgetting is confirmed")]
async fn forgetting_is_confirmed(world: &mut WebWorld) {
    press(world).await;
}

// Asked for the way the page asks, for the account the scenario names, and taken out of the email
// the way a reader takes it out of their mail. Nobody need be signed in to this browser for it:
// what the scenario is about is who follows the link.
#[given(expr = "a link to confirm forgetting has been sent to {string}")]
async fn a_link_to_confirm_forgetting_has_been_sent_to(world: &mut WebWorld, address: String) {
    ask_to_forget(&address).await;
    let link = to_confirm_forgetting(&address)
        .await
        .pop()
        .and_then(|email| email.link)
        .expect("No link to confirm forgetting was sent.");
    world.link_in_hand = Some(link);
    // Held by its id, because once forgotten it is no longer found by its address.
    world.account_held = Some(details_of_account(&address).await.id);
    world.address_in_hand = Some(address);
}

// A link made for confirming an address, followed as though it were one for forgetting: what a
// reader would do by editing the address.
#[when("the link to confirm the email address is followed as a link to confirm forgetting")]
async fn the_link_to_confirm_the_email_address_is_followed_as_a_link_to_confirm_forgetting(
    world: &mut WebWorld,
) {
    let link = world
        .link_in_hand
        .as_deref()
        .expect("The scenario has no link.");
    let followed = Url::parse(link).unwrap_or_else(|_| panic!("{link} is no address."));
    let query = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    world
        .page()
        .goto(&format!("{}{FORGET_ACCOUNT}{query}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The link would not open: {failure}"));
}

// What happened ------------------------------------------------------------------------------

#[then(expr = "a link to confirm forgetting is emailed to {string}")]
async fn a_link_to_confirm_forgetting_is_emailed_to(_world: &mut WebWorld, address: String) {
    let sent = to_confirm_forgetting(&address).await;
    assert_eq!(sent.len(), 1, "No link to confirm forgetting was sent.");
}

#[then("the reader is told what forgetting the account means")]
async fn the_reader_is_told_what_forgetting_the_account_means(world: &mut WebWorld) {
    assert!(
        content_of(world)
            .await
            .contains(words_for("forgetAccount.confirm.explanation")),
        "The page does not say what forgetting means."
    );
}

#[then("the reader is told the last administrator cannot be forgotten")]
async fn the_reader_is_told_the_last_administrator_cannot_be_forgotten(world: &mut WebWorld) {
    assert!(
        content_of(world)
            .await
            .contains(words_for("forgetAccount.lastAdministrator.explanation")),
        "The page does not say the last administrator cannot be forgotten."
    );
}

#[then("the reader is told their account has been forgotten")]
async fn the_reader_is_told_their_account_has_been_forgotten(world: &mut WebWorld) {
    assert!(
        content_of(world)
            .await
            .contains(words_for("forgetAccount.forgotten.explanation")),
        "The page does not say the account has been forgotten."
    );
}

#[then(regex = r"^the account the link was sent for has (\d+) sessions?$")]
async fn the_account_the_link_was_sent_for_has_sessions(world: &mut WebWorld, count: usize) {
    let held = world
        .account_held
        .as_deref()
        .expect("The scenario holds no account.");
    assert_eq!(sessions_of_id(held).await, count);
}
