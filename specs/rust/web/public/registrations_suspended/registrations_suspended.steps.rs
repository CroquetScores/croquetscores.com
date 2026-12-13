//! The pages that ask a service outside the site, with that service taken down and brought back
//! by the scenario. The TypeScript is
//! `specs/web/public/registrations-suspended/registrationsSuspended.steps.ts`.
use cucumber::{given, then, when};
use url::Url;

use crate::support::control::emails_for;
use crate::support::languages::unmarked;
use crate::support::recaptcha::{Service, take_down};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

// Who the site is told administers it (support/site.rs).
const ADMINISTRATOR: &str = "administrator@example.com";

const REGISTRATIONS_SUSPENDED: &str = "/account/registrations-suspended";

// Taking services down and bringing them back ------------------------------------------------

#[given("reCAPTCHA cannot be reached")]
async fn recaptcha_cannot_be_reached(_world: &mut WebWorld) {
    take_down(Service::Recaptcha, true).await;
}

#[given("reCAPTCHA can be reached again")]
async fn recaptcha_can_be_reached_again(_world: &mut WebWorld) {
    take_down(Service::Recaptcha, false).await;
}

#[given("Have I Been Pwned cannot be reached")]
async fn have_i_been_pwned_cannot_be_reached(_world: &mut WebWorld) {
    take_down(Service::HaveIBeenPwned, true).await;
}

#[given("Have I Been Pwned can be reached again")]
async fn have_i_been_pwned_can_be_reached_again(_world: &mut WebWorld) {
    take_down(Service::HaveIBeenPwned, false).await;
}

// The page -----------------------------------------------------------------------------------

#[when("the registrations suspended page is opened")]
async fn the_registrations_suspended_page_is_opened(world: &mut WebWorld) {
    world
        .page()
        .goto(
            &format!("{}{REGISTRATIONS_SUSPENDED}", world.base_url),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("{REGISTRATIONS_SUSPENDED} would not open: {failure}"));
}

#[then("the registrations suspended page is shown")]
async fn the_registrations_suspended_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), REGISTRATIONS_SUSPENDED);
    let heading = world
        .page()
        .locator("main h1")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(
        unmarked(&heading),
        words_for("registrationsSuspended.title")
    );
}

#[then("the reader is told registering is suspended")]
async fn the_reader_is_told_registering_is_suspended(world: &mut WebWorld) {
    let content = world
        .page()
        .locator("main")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        unmarked(&content).contains(words_for("registrationsSuspended.explanation")),
        "The page does not say registering is suspended."
    );
}

// What was and was not changed ---------------------------------------------------------------

// Signed in with it, as a reader would find out whether their old password still works: nothing
// else says so without asking the hash.
#[then(expr = "the reader can sign in as {string} with the password {string}")]
async fn the_reader_can_sign_in_as_with_the_password(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    let page = world.page();
    page.goto(&format!("{}/account/sign-in", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The sign-in page would not open: {failure}"));
    page.locator(r#"section.dialog input[name="emailAddress"]"#)
        .fill(&address, None)
        .await
        .unwrap_or_else(|failure| panic!("The address could not be typed: {failure}"));
    page.locator(r#"section.dialog input[name="password"]"#)
        .fill(&password, None)
        .await
        .unwrap_or_else(|failure| panic!("The password could not be typed: {failure}"));
    page.locator(r#"section.dialog button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
    // Signing in with nowhere to go back to ends at the admin, which has a menu of its own; the
    // public pages' menu is what says who is signed in.
    page.goto(&format!("{}/", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The home page would not open: {failure}"));
    let signed_in = page
        .locator(r#"details.account-menu form[action="/account/sign-out"]"#)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert!(
        signed_in > 0,
        "{address} could not sign in with that password."
    );
}

#[then(expr = "the administrator is emailed that {string} cannot be reached")]
async fn the_administrator_is_emailed_that_cannot_be_reached(
    _world: &mut WebWorld,
    service: String,
) {
    let told = emails_for(ADMINISTRATOR)
        .await
        .into_iter()
        .filter(|email| {
            email.kind == "Email.RegistrationsSuspended"
                && email.fill.as_ref().and_then(|fill| fill.get("service")) == Some(&service)
        })
        .count();
    assert_eq!(told, 1, "The administrator was told {told} times.");
}
