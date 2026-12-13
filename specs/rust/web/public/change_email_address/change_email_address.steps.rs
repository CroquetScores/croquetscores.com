//! The change email address page, and the page its link opens, in a real browser. The link is
//! taken out of the email the queue holds, as a reader takes it out of their mail, and followed at
//! the scenario's own site. The TypeScript steps are
//! `specs/web/public/change-email-address/changeEmailAddress.steps.ts`.
use cucumber::{given, then, when};
use url::Url;

use crate::support::answers::{open_and_keep_the_answer, post_and_keep_the_answer};
use crate::support::control::{QueuedEmail, emails_for};
use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const CHANGE_EMAIL_ADDRESS: &str = "/account/change-email-address";
const DIALOG: &str = "section.dialog";

/// What English says for `key`, filled in with `fill`.
fn words(key: &str, fill: &[(&str, &str)]) -> String {
    fill.iter()
        .fold(words_for(key).to_owned(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), value)
        })
}

async fn open(world: &mut WebWorld) {
    open_and_keep_the_answer(world, CHANGE_EMAIL_ADDRESS).await;
}

#[given("the change email address page is open")]
async fn the_change_email_address_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the change email address page is opened")]
async fn the_change_email_address_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

// Whatever it is posted, since what is posted is not what is being asked about: only whether
// there is a page there to take it.
#[when("the change email address page is posted to")]
async fn the_change_email_address_page_is_posted_to(world: &mut WebWorld) {
    post_and_keep_the_answer(
        world,
        CHANGE_EMAIL_ADDRESS,
        &[
            ("emailAddress", "sam@example.org"),
            ("currentPassword", "correct horse battery staple"),
        ],
    )
    .await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[when("the change email address page is opened with scripting off")]
async fn the_change_email_address_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

#[then("the change email address page is shown")]
async fn the_change_email_address_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), CHANGE_EMAIL_ADDRESS);
    let title = world
        .page()
        .locator(".dialog-title")
        .text_content()
        .await
        .expect("the title read")
        .unwrap_or_default();
    assert_eq!(unmarked(&title), words("changeEmailAddress.title", &[]));
}

#[then("the dialog asks for a new email address")]
async fn the_dialog_asks_for_a_new_email_address(world: &mut WebWorld) {
    let input = world
        .page()
        .locator(DIALOG)
        .get_by_label(&words("changeEmailAddress.emailAddress", &[]), true);
    assert_eq!(
        input.count().await.expect("the fields counted"),
        1,
        "It does not ask for an address."
    );
    assert_eq!(
        input.get_attribute("type").await.expect("the field read"),
        Some("email".to_owned())
    );
}

async fn type_address(world: &WebWorld, typed: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="emailAddress"]"#))
        .fill(typed, None)
        .await
        .unwrap_or_else(|failure| panic!("The address could not be typed: {failure}"));
}

#[given(expr = "the new email address {string} is typed")]
async fn the_new_email_address_is_typed(world: &mut WebWorld, typed: String) {
    type_address(world, &typed).await;
}

// What was queued ---------------------------------------------------------------------------

async fn queued_for(address: &str, kind: &str) -> Vec<QueuedEmail> {
    emails_for(address)
        .await
        .into_iter()
        .filter(|email| !email.given_up && email.kind == kind)
        .collect()
}

#[then(expr = "a link to confirm the new email address is emailed to {string}")]
async fn a_link_to_confirm_the_new_email_address_is_emailed_to(
    _world: &mut WebWorld,
    address: String,
) {
    let sent = queued_for(&address, "Email.ConfirmNewEmailAddress").await;
    assert_eq!(sent.len(), 1, "No link to confirm was sent to {address}.");
}

#[then(expr = "no link to confirm the new email address is emailed to {string}")]
async fn no_link_to_confirm_the_new_email_address_is_emailed_to(
    _world: &mut WebWorld,
    address: String,
) {
    let sent = queued_for(&address, "Email.ConfirmNewEmailAddress").await;
    assert_eq!(sent.len(), 0, "A link to confirm was sent to {address}.");
}

#[then(expr = "{string} is sent an email saying it has an account already")]
async fn is_sent_an_email_saying_it_has_an_account_already(_world: &mut WebWorld, address: String) {
    let sent = queued_for(&address, "Email.AlreadyHasAnAccount").await;
    assert_eq!(sent.len(), 1, "{address} was not told.");
}

#[then(expr = "{string} is sent an email saying the account has moved to {string}")]
async fn is_sent_an_email_saying_the_account_has_moved_to(
    _world: &mut WebWorld,
    address: String,
    moved_to: String,
) {
    let sent = queued_for(&address, "Email.EmailAddressChanged").await;
    assert_eq!(sent.len(), 1, "{address} was not told.");
    assert_eq!(
        sent[0]
            .fill
            .as_ref()
            .and_then(|fill| fill.get("emailAddress")),
        Some(&moved_to)
    );
}

// Asking, following and confirming ------------------------------------------------------------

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

// Asked for the way a reader asks, on the page, signed in as the scenario has signed them in.
async fn ask_to_move_to(world: &mut WebWorld, address: &str) {
    open(world).await;
    type_address(world, address).await;
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="currentPassword"]"#))
        .fill("correct horse battery staple", None)
        .await
        .unwrap_or_else(|failure| panic!("The password could not be typed: {failure}"));
    press(world).await;
}

#[given(expr = "changing the email address to {string} has been asked for")]
async fn changing_the_email_address_to_has_been_asked_for(world: &mut WebWorld, address: String) {
    ask_to_move_to(world, &address).await;
}

async fn follow(world: &WebWorld, address: &str) {
    let sent = queued_for(address, "Email.ConfirmNewEmailAddress").await;
    let link = sent
        .last()
        .and_then(|email| email.link.clone())
        .unwrap_or_else(|| panic!("No link to confirm was sent to {address}."));
    let followed = Url::parse(&link).expect("the link is an address");
    let search = followed.query().map_or_default(|query| format!("?{query}"));
    world
        .page()
        .goto(
            &format!("{}{}{search}", world.base_url, followed.path()),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The link would not open: {failure}"));
}

#[when(expr = "the link emailed to {string} is followed")]
async fn the_link_emailed_to_is_followed(world: &mut WebWorld, address: String) {
    follow(world, &address).await;
}

#[given(expr = "the link emailed to {string} has been followed")]
async fn the_link_emailed_to_has_been_followed(world: &mut WebWorld, address: String) {
    follow(world, &address).await;
}

#[when("moving the account is confirmed")]
async fn moving_the_account_is_confirmed(world: &mut WebWorld) {
    press(world).await;
}

// The whole of it, as a reader does it: asked, followed and confirmed.
async fn move_to(world: &mut WebWorld, address: &str) {
    ask_to_move_to(world, address).await;
    follow(world, address).await;
    press(world).await;
}

#[given(expr = "the account has been moved to {string}")]
#[when(expr = "the account has been moved to {string}")]
async fn the_account_has_been_moved_to(world: &mut WebWorld, address: String) {
    move_to(world, &address).await;
}

#[when(expr = "the account is moved to {string}")]
async fn the_account_is_moved_to(world: &mut WebWorld, address: String) {
    move_to(world, &address).await;
}

// What the page says --------------------------------------------------------------------------

async fn said(world: &WebWorld) -> String {
    unmarked(
        &world
            .page()
            .locator("main")
            .text_content()
            .await
            .expect("the page read")
            .unwrap_or_default(),
    )
}

#[then(expr = "the page says the account will move to {string}")]
async fn the_page_says_the_account_will_move_to(world: &mut WebWorld, address: String) {
    assert!(
        said(world).await.contains(&words(
            "changeEmailAddress.confirm.explanation",
            &[("emailAddress", &address)],
        )),
        "The page does not say the account will move to {address}."
    );
}

#[then("the page says the link no longer works")]
async fn the_page_says_the_link_no_longer_works(world: &mut WebWorld) {
    assert!(
        said(world)
            .await
            .contains(&words("changeEmailAddress.noLongerWorks.title", &[])),
        "The page does not say the link no longer works."
    );
}
