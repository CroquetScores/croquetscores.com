//! A reader at the register page, in a real browser. The TypeScript is
//! `specs/web/public/register/register.steps.ts`.
//!
//! The page is guarded by reCAPTCHA, so these scenarios run with scripting on and with a check of
//! their own standing in for Google: the token the real script would fill in is typed into the
//! form instead, and what the scenario's check makes of a reader is what the scenario said.
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FetchOptions;

use crate::support::browser::with_scripting;
use crate::support::control::{accounts_for, ask, emails_for, encoded, tokens_judged};
use crate::support::world::WebWorld;

const REGISTER_PATH: &str = "/account/register";
const TOKEN_FIELD: &str = "recaptchaToken";

const DIALOG: &str = "section.dialog";

// What the script would have filled in. Anything Google would stand behind will do: what the
// scenario's check looks at is whether there is a token at all, and what the scenario has said
// about its reader.
const A_TOKEN: &str = "a token reCAPTCHA's script filled in";

fn in_dialog(world: &WebWorld, selector: &str) -> Locator {
    world.page().locator(format!("{DIALOG} {selector}"))
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

// Filling the form in ------------------------------------------------------------------------

async fn type_address(world: &WebWorld, address: &str) {
    in_dialog(world, r#"input[name="emailAddress"]"#)
        .fill(address, None)
        .await
        .unwrap_or_else(|failure| panic!("The address could not be typed: {failure}"));
}

async fn fill_in(world: &WebWorld, address: &str) {
    type_address(world, address).await;
    // Put there the way the script would put it, rather than typed: nobody can type into a hidden
    // field, and a browser will not let a scenario either.
    world
        .page()
        // What an assignment is worth, the value given, is no matter here.
        .evaluate::<(), serde_json::Value>(
            &format!(
                "document.getElementsByName({})[0].value = {}",
                serde_json::Value::from(TOKEN_FIELD),
                serde_json::Value::from(A_TOKEN)
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The token could not be put in the form: {failure}"));
}

// Filled in as a reader who means to register fills it in, which is agreeing to the terms of use
// as well as giving an address (register.feature).
#[given(expr = "the register form is filled in for {string}")]
async fn the_register_form_is_filled_in_for(world: &mut WebWorld, address: String) {
    fill_in(world, &address).await;
    in_dialog(world, r#"input[name="termsOfUse"]"#)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The terms of use could not be agreed to: {failure}"));
}

#[given(expr = "the register form is filled in for {string} without agreeing to the terms of use")]
async fn the_register_form_is_filled_in_for_without_agreeing_to_the_terms_of_use(
    world: &mut WebWorld,
    address: String,
) {
    fill_in(world, &address).await;
}

// The form the page showed, sent twice as it stands, the way a browser sends it again when the
// first answer never arrived. Sent from the scenario rather than pressed, because a second press
// is held by the page's script while the first is on its way, and what this is about is the site.
#[when(expr = "the form is sent twice for {string}")]
async fn the_form_is_sent_twice_for(world: &mut WebWorld, address: String) {
    let action = in_dialog(world, "form")
        .get_attribute("action")
        .await
        .unwrap_or_else(|failure| panic!("The form could not be read: {failure}"))
        .expect("The form says nowhere to send it.");
    // Written as a browser writes a form, since the browser's request context is given its body
    // as text here and not as fields.
    let form = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs([
            ("emailAddress", address.as_str()),
            (TOKEN_FIELD, A_TOKEN),
            ("termsOfUse", "on"),
        ])
        .finish();
    let requests = world
        .context()
        .request()
        .await
        .expect("the browser's request context");
    for _ in 0..2 {
        let headers = HashMap::from([
            ("sec-fetch-site".to_owned(), "same-origin".to_owned()),
            (
                "content-type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            ),
        ]);
        let mut options = FetchOptions::builder()
            .headers(headers)
            .post_data(form.clone())
            .build();
        options.max_redirects = Some(0);
        let answer = requests
            .post(&format!("{}{action}", world.base_url), options)
            .await
            .unwrap_or_else(|failure| panic!("{action} was not answered: {failure}"));
        assert_eq!(answer.status(), 303, "It was answered {}.", answer.status());
    }
}

// Typed and nothing more, leaving the token to whatever the page's script does with it.
#[given(expr = "the email address {string} is typed")]
async fn the_email_address_is_typed(world: &mut WebWorld, address: String) {
    type_address(world, &address).await;
}

// A form sent with nothing in the token field, which is what a browser that never ran the script
// sends. The page is opened with scripting on all the same, because a browser without it is sent
// away before the form arrives: that is the other half of the same rule, and this is the half
// about a form that reaches the site unjudged.
#[when(expr = "a registration for {string} arrives without reCAPTCHA's judgement")]
async fn a_registration_arrives_without_recaptchas_judgement(
    world: &mut WebWorld,
    address: String,
) {
    world.recaptcha_blocked.store(true, Ordering::SeqCst);
    with_scripting(world, None).await;
    world
        .page()
        .goto(&format!("{}{REGISTER_PATH}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{REGISTER_PATH} would not open: {failure}"));
    type_address(world, &address).await;
    in_dialog(world, r#"button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

// What the page asks for ---------------------------------------------------------------------

#[then("the dialog does not ask for a name")]
async fn the_dialog_does_not_ask_for_a_name(world: &mut WebWorld) {
    let asking = world.page().locator(DIALOG).get_by_label("Name", true);
    assert_eq!(count_of(&asking).await, 0, "The dialog asks for a name.");
}

#[then("the dialog does not ask for a password")]
async fn the_dialog_does_not_ask_for_a_password(world: &mut WebWorld) {
    let asking = world.page().locator(DIALOG).get_by_label("Password", true);
    assert_eq!(
        count_of(&asking).await,
        0,
        "The dialog asks for a password."
    );
}

// Found by name rather than by what it says, because it says nothing: a hidden field has no
// label, and nobody reading the page knows it is there.
#[then("the form carries reCAPTCHA's token")]
async fn the_form_carries_recaptchas_token(world: &mut WebWorld) {
    let field = in_dialog(
        world,
        &format!(r#"form input[type="hidden"][name="{TOKEN_FIELD}"]"#),
    );
    assert_eq!(count_of(&field).await, 1, "The form carries no token.");
}

#[then("reCAPTCHA judged a token asked for once the form was filled in")]
async fn recaptcha_judged_a_token_asked_for_once_the_form_was_filled_in(_world: &mut WebWorld) {
    assert_eq!(
        tokens_judged().await,
        ["a token asked for once the form was filled in"]
    );
}

// What the reader is told --------------------------------------------------------------------

// What was kept ------------------------------------------------------------------------------

#[then(expr = "{string} has an account")]
async fn has_an_account(_world: &mut WebWorld, address: String) {
    assert_eq!(accounts_for(&address).await, 1);
}

#[then(expr = "{string} has no account")]
async fn has_no_account(_world: &mut WebWorld, address: String) {
    // An address that breaks its own rules never had an account and cannot be looked for at all:
    // what this asks is that nothing was recorded for what was typed, and an address nothing
    // could have recorded answers it. So the control is asked here rather than through
    // `accounts_for`, which fails where the control does not answer in JSON: an answer that is
    // not JSON is taken for none, and one that is must count none.
    let answer = ask(&format!(
        "/accounts/count?emailAddress={}",
        encoded(&address)
    ))
    .await;
    let counted = match serde_json::from_str::<serde_json::Value>(&answer.body) {
        Err(_) => Some(0),
        Ok(said) => said.get("count").and_then(serde_json::Value::as_u64),
    };
    assert_eq!(counted, Some(0), "The control answered {}.", answer.body);
}

#[then(expr = "{string} is sent one email")]
async fn is_sent_one_email(_world: &mut WebWorld, address: String) {
    let sent = emails_for(&address)
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .count();
    assert_eq!(sent, 1, "{sent} emails were sent.");
}

#[then(expr = "a link to confirm the email address is emailed to {string}")]
async fn a_link_to_confirm_the_email_address_is_emailed_to(_world: &mut WebWorld, address: String) {
    let waiting: Vec<_> = emails_for(&address)
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    let last = waiting
        .last()
        .unwrap_or_else(|| panic!("Nothing is queued for {address}."));
    assert_eq!(last.kind, "Email.ConfirmAddress");
}
