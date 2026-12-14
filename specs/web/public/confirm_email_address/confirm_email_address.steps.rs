//! The reader's side of confirming: an account and a link put there the way registering puts them
//! there, the link followed in a real browser, and what the page says read back off it. The
//! TypeScript steps were `specs/web/public/confirm-email-address/confirmEmailAddress.steps.ts`.
//!
//! The account is made by sending the application's own registration rather than by writing rows,
//! because the link is the point of these scenarios and only registering makes one. What it queues
//! is read out of the queue, as a reader reads it out of their mail.
use cucumber::{given, then, when};
use url::Url;

use crate::support::control::{details_of_account, latest_link_to};
use crate::support::languages::unmarked;
use crate::support::links::alter_link;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const CONFIRM_EMAIL_ADDRESS: &str = "/account/confirm-email-address";
const SIGN_IN: &str = "/account/sign-in";
const NEW_CONFIRMATION_LINK: &str = "/account/new-confirmation-link";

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

async fn told_that(world: &WebWorld, key: &str) {
    let said = words_for(key);
    let content = content_of(world).await;
    assert!(content.contains(said), "The page does not say: {said}");
}

// Found by where it leads rather than by the whole address, since a link may carry the reader's
// link on with it.
async fn links_to(world: &WebWorld, path: &str) -> usize {
    world
        .page()
        .locator(format!(r#"main a[href^="{path}"]"#))
        .count()
        .await
        .expect("the links counted")
}

// The link as it reached the reader's inbox, pointed at the application this scenario is talking
// to: the site's own address is the one the emails are made with, and it is not where this
// scenario's application is listening.
fn as_followed_here(world: &WebWorld, link: &str) -> String {
    let followed = Url::parse(link).unwrap_or_else(|_| panic!("{link} is no address."));
    let query = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    format!("{}{}{query}", world.base_url, followed.path())
}

fn link_in_hand(world: &WebWorld) -> &str {
    world
        .link_in_hand
        .as_deref()
        .expect("The scenario has no link.")
}

async fn follow(world: &WebWorld) {
    let followed = as_followed_here(world, link_in_hand(world));
    world
        .page()
        .goto(&followed, None)
        .await
        .unwrap_or_else(|failure| panic!("The link would not open: {failure}"));
}

// What registering left behind ---------------------------------------------------------------

#[given(expr = "a link to confirm the email address has been sent to {string}")]
async fn a_link_to_confirm_the_email_address_has_been_sent_to(
    world: &mut WebWorld,
    address: String,
) {
    world.link_in_hand = Some(latest_link_to(&address, None).await);
    // Named for the scenario's later steps, so that one reading "the new link" knows whose mail
    // to read.
    world.address_in_hand = Some(address);
}

#[given("the link has been altered")]
async fn the_link_has_been_altered(world: &mut WebWorld) {
    world.link_in_hand = Some(alter_link(link_in_hand(world)));
}

// Following it -------------------------------------------------------------------------------

// Given and When alike: a scenario that follows the link on its way to something else says so
// with Given.
#[given("the link is followed")]
#[when("the link is followed")]
async fn the_link_is_followed(world: &mut WebWorld) {
    follow(world).await;
}

// The scenarios' browser has scripting switched off unless a step asks for it back, so this is the
// same following. It is said in the scenario all the same, because what that scenario is about is
// that the page works without it.
#[when("the link is followed with scripting off")]
async fn the_link_is_followed_with_scripting_off(world: &mut WebWorld) {
    follow(world).await;
}

// Filling it in ------------------------------------------------------------------------------

async fn type_into(world: &WebWorld, field: &str, given: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="{field}"]"#))
        .fill(given, None)
        .await
        .unwrap_or_else(|failure| panic!("The {field} could not be typed: {failure}"));
}

#[given(expr = "the name typed as {string}")]
async fn the_name_typed_as(world: &mut WebWorld, name: String) {
    type_into(world, "name", &name).await;
}

#[given(expr = "the password typed as {string}")]
async fn the_password_typed_as(world: &mut WebWorld, password: String) {
    type_into(world, "password", &password).await;
}

#[given(expr = "the confirm password typed as {string}")]
async fn the_confirm_password_typed_as(world: &mut WebWorld, password: String) {
    type_into(world, "passwordConfirmation", &password).await;
}

// What the page is ---------------------------------------------------------------------------

#[then("the confirm email address page is shown")]
async fn the_confirm_email_address_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(
        at.path(),
        CONFIRM_EMAIL_ADDRESS,
        "The reader is somewhere else."
    );
    let heading = world
        .page()
        .locator("main h1")
        .text_content()
        .await
        .expect("the heading read")
        .unwrap_or_default();
    assert_eq!(unmarked(&heading), words_for("confirmEmailAddress.title"));
}

#[then("the dialog asks for the confirm password")]
async fn the_dialog_asks_for_the_confirm_password(world: &mut WebWorld) {
    let input = world
        .page()
        .locator(DIALOG)
        .get_by_label(words_for("confirmEmailAddress.confirmPassword"), true);
    assert_eq!(
        input.count().await.expect("the fields counted"),
        1,
        "The dialog does not ask for the confirm password."
    );
    assert_eq!(
        input.get_attribute("type").await.expect("the field read"),
        Some("password".to_owned())
    );
}

#[then("the page has no form to fill in")]
async fn the_page_has_no_form_to_fill_in(world: &mut WebWorld) {
    let forms = world
        .page()
        .locator(format!("{DIALOG} form"))
        .count()
        .await
        .expect("the forms counted");
    assert_eq!(forms, 0, "There is still a form on the page.");
}

#[then(expr = "the name in the form is {string}")]
async fn the_name_in_the_form_is(world: &mut WebWorld, name: String) {
    let value = world
        .page()
        .locator(format!(r#"{DIALOG} input[name="name"]"#))
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be read: {failure}"));
    assert_eq!(value, name);
}

// What the reader is told --------------------------------------------------------------------

#[then("the reader is told their email address is confirmed")]
async fn the_reader_is_told_their_email_address_is_confirmed(world: &mut WebWorld) {
    told_that(world, "confirmEmailAddress.confirmed.explanation").await;
}

#[then("the reader is told the link has expired")]
async fn the_reader_is_told_the_link_has_expired(world: &mut WebWorld) {
    told_that(world, "confirmEmailAddress.expired.explanation").await;
}

// Every page a link opens can say it, each in its own words; what the scenario asks is that the
// reader was told.
#[then("the reader is told the link no longer works")]
async fn the_reader_is_told_the_link_no_longer_works(world: &mut WebWorld) {
    let content = content_of(world).await;
    let said = [
        "confirmEmailAddress.noLongerWorks.explanation",
        "newConfirmationLink.noLongerWorks.explanation",
        "setNewPassword.noLongerWorks.explanation",
        "setNewPassword.expired.explanation",
        "forgetAccount.noLongerWorks.explanation",
    ];
    assert!(
        said.iter().any(|&key| content.contains(words_for(key))),
        "No page says the link no longer works."
    );
}

// Either page can say it: the one a link opens, and the one that trades an expired link for a new
// one. Both say it in their own words, and what the scenario is asking is that the reader was
// told.
#[then("the reader is told their email address is already confirmed")]
async fn the_reader_is_told_their_email_address_is_already_confirmed(world: &mut WebWorld) {
    let content = content_of(world).await;
    let said = [
        "confirmEmailAddress.alreadyConfirmed.explanation",
        "newConfirmationLink.alreadyConfirmed.explanation",
    ];
    assert!(
        said.iter().any(|&key| content.contains(words_for(key))),
        "Neither page says the address is already confirmed."
    );
}

// Beneath the field it is about, found by what the field announces, so that a message drawn
// somewhere on the page and not tied to the field does not count.
#[then("the reader is told the password was typed differently the second time")]
async fn the_reader_is_told_the_password_was_typed_differently_the_second_time(
    world: &mut WebWorld,
) {
    let described = world
        .page()
        .locator(format!(r#"{DIALOG} input[name="passwordConfirmation"]"#))
        .get_attribute("aria-describedby")
        .await
        .expect("the field read")
        .expect("The field announces no message.");
    let message = world
        .page()
        .locator(format!("#{described}"))
        .text_content()
        .await
        .expect("the message read")
        .unwrap_or_default();
    assert_eq!(
        unmarked(&message).trim(),
        words_for("Password.ConfirmationDiffers")
    );
}

// Where it points ----------------------------------------------------------------------------

#[then("the page links to the sign in page")]
async fn the_page_links_to_the_sign_in_page(world: &mut WebWorld) {
    assert!(
        links_to(world, SIGN_IN).await > 0,
        "Nothing points to signing in."
    );
}

#[then("the page links to the new confirmation link page")]
async fn the_page_links_to_the_new_confirmation_link_page(world: &mut WebWorld) {
    assert!(
        links_to(world, NEW_CONFIRMATION_LINK).await > 0,
        "Nothing offers a new link."
    );
}

#[then("the page does not link to the new confirmation link page")]
async fn the_page_does_not_link_to_the_new_confirmation_link_page(world: &mut WebWorld) {
    assert_eq!(
        links_to(world, NEW_CONFIRMATION_LINK).await,
        0,
        "The page offers a new link, and there is none to be had."
    );
}

// What was kept ------------------------------------------------------------------------------

#[then(expr = "the email address {string} is confirmed")]
async fn the_email_address_is_confirmed(_world: &mut WebWorld, address: String) {
    let account = details_of_account(&address).await;
    assert!(account.confirmed, "It is not confirmed.");
}

#[then(expr = "the email address {string} is not confirmed")]
async fn the_email_address_is_not_confirmed(_world: &mut WebWorld, address: String) {
    let account = details_of_account(&address).await;
    assert!(!account.confirmed, "It is confirmed.");
}

#[then(expr = "the account for the email address {string} is called {string}")]
async fn the_account_for_the_email_address_is_called(
    _world: &mut WebWorld,
    address: String,
    name: String,
) {
    assert_eq!(details_of_account(&address).await.name, Some(name));
}
