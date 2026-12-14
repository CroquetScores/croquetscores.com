//! The change password page, in a real browser. Every password is typed as a reader types it, and
//! the dialog submitted by its button. The TypeScript steps were
//! `specs/web/public/change-password/changePassword.steps.ts`.
use cucumber::{given, then, when};
use url::Url;

use crate::support::answers::{open_and_keep_the_answer, post_and_keep_the_answer};
use crate::support::control::{check_password_of, emails_for};
use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const CHANGE_PASSWORD: &str = "/account/change-password";
const DIALOG: &str = "section.dialog";

async fn open(world: &mut WebWorld) {
    open_and_keep_the_answer(world, CHANGE_PASSWORD).await;
}

#[given("the change password page is open")]
async fn the_change_password_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the change password page is opened")]
async fn the_change_password_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

// Whatever it is posted, since what is posted is not what is being asked about: only whether
// there is a page there to take it.
#[when("the change password page is posted to")]
async fn the_change_password_page_is_posted_to(world: &mut WebWorld) {
    post_and_keep_the_answer(
        world,
        CHANGE_PASSWORD,
        &[
            ("currentPassword", "correct horse battery staple"),
            ("password", "staple battery horse correct"),
            ("passwordConfirmation", "staple battery horse correct"),
        ],
    )
    .await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[when("the change password page is opened with scripting off")]
async fn the_change_password_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

#[then("the change password page is shown")]
async fn the_change_password_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), CHANGE_PASSWORD);
    let title = world
        .page()
        .locator(".dialog-title")
        .text_content()
        .await
        .expect("the title read")
        .unwrap_or_default();
    assert_eq!(unmarked(&title), words_for("changePassword.title"));
}

// Asked for by a field of the kind that hides what is typed, found by its label, which is what a
// reader and a screen reader know it by.
async fn asks_for(world: &WebWorld, label: &str) {
    let input = world
        .page()
        .locator(DIALOG)
        .get_by_label(words_for(label), true);
    assert_eq!(
        input.count().await.expect("the fields counted"),
        1,
        "The dialog does not ask for {label}."
    );
    assert_eq!(
        input.get_attribute("type").await.expect("the field read"),
        Some("password".to_owned())
    );
}

#[then("the dialog asks for the current password")]
async fn the_dialog_asks_for_the_current_password(world: &mut WebWorld) {
    asks_for(world, "changePassword.currentPassword").await;
}

#[then("the dialog asks for a new password")]
async fn the_dialog_asks_for_a_new_password(world: &mut WebWorld) {
    asks_for(world, "changePassword.password").await;
}

#[then("the dialog asks for the new password again")]
async fn the_dialog_asks_for_the_new_password_again(world: &mut WebWorld) {
    asks_for(world, "changePassword.passwordConfirmation").await;
}

async fn type_into(world: &WebWorld, field: &str, typed: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="{field}"]"#))
        .fill(typed, None)
        .await
        .unwrap_or_else(|failure| panic!("{field} could not be typed in: {failure}"));
}

#[given(expr = "the current password {string} is typed")]
async fn the_current_password_is_typed(world: &mut WebWorld, typed: String) {
    type_into(world, "currentPassword", &typed).await;
}

#[given(expr = "the new password {string} is typed")]
async fn the_new_password_is_typed(world: &mut WebWorld, typed: String) {
    type_into(world, "password", &typed).await;
}

#[given(expr = "the new password is typed again as {string}")]
async fn the_new_password_is_typed_again_as(world: &mut WebWorld, typed: String) {
    type_into(world, "passwordConfirmation", &typed).await;
}

#[then("every password field is empty")]
async fn every_password_field_is_empty(world: &mut WebWorld) {
    let fields = world
        .page()
        .locator(format!(r#"{DIALOG} input[type="password"]"#))
        .all()
        .await
        .expect("the password fields found");
    assert!(!fields.is_empty(), "The dialog has no password field.");
    for field in fields {
        assert_eq!(
            field.input_value(None).await.expect("the field read"),
            "",
            "A password was put back."
        );
    }
}

// Checked against the hash the account keeps, as signing in would check it, without signing in:
// a scenario held by the sign in limit could not.
async fn matches(address: &str, password: &str) -> bool {
    check_password_of(address, password).await.matches
}

#[then(expr = "the account for the email address {string} has the password {string}")]
async fn the_account_for_the_email_address_has_the_password(
    _world: &mut WebWorld,
    address: String,
    password: String,
) {
    assert!(
        matches(&address, &password).await,
        "That is not its password."
    );
}

#[then(expr = "the account for the email address {string} does not have the password {string}")]
async fn the_account_for_the_email_address_does_not_have_the_password(
    _world: &mut WebWorld,
    address: String,
    password: String,
) {
    assert!(
        !matches(&address, &password).await,
        "That is still its password."
    );
}

#[then(expr = "{string} is sent an email saying their password was changed")]
async fn is_sent_an_email_saying_their_password_was_changed(
    _world: &mut WebWorld,
    address: String,
) {
    let sent = emails_for(&address)
        .await
        .into_iter()
        .filter(|email| !email.given_up && email.kind == "Email.PasswordChanged")
        .count();
    assert_eq!(sent, 1, "No email says the password was changed.");
}
