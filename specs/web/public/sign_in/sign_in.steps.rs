//! A reader at the sign in page, in a real browser. The TypeScript steps were
//! `specs/web/public/sign-in/signIn.steps.ts`.
//!
//! Signing in is done by filling the form in and pressing its button, as a reader does, so that
//! what these scenarios prove is that the page works and not that the operation behind it does —
//! which is proved with the operation. Having signed in, as what a scenario about something else
//! starts from, is the exception, and says why where it is done.
use cucumber::{given, then, when};
use playwright_rs::protocol::BoundingBox;
use url::Url;

use crate::support::browser::with_scripting;
use crate::support::buttons::drawn_beside_a_button;
use crate::support::headers::telling;
use crate::support::languages::unmarked;
use crate::support::world::WebWorld;

const SIGN_IN: &str = "/account/sign-in";
const DIALOG: &str = "section.dialog";

/// A value written into an address as JavaScript's `encodeURIComponent` writes it, which is how
/// the TypeScript steps write where to go back to: a space as `%20`, not as a form's `+`.
fn encode_uri_component(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

async fn open(world: &WebWorld, go_back: Option<&str>) {
    let to = match go_back {
        None => format!("{}{SIGN_IN}", world.base_url),
        Some(go_back) => format!(
            "{}{SIGN_IN}?return={}",
            world.base_url,
            encode_uri_component(go_back)
        ),
    };
    world
        .page()
        .goto(&to, None)
        .await
        .unwrap_or_else(|failure| panic!("{SIGN_IN} would not open: {failure}"));
}

// Opening the page ---------------------------------------------------------------------------

// The scenarios' browser has scripting switched off unless a step asks for it back, so this is
// the same opening; it is said all the same, because what the scenario is about is that the page
// works without it.
#[when("the sign in page is opened with scripting off")]
async fn the_sign_in_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world, None).await;
}

#[given(expr = "the sign in page is open, to go back to {string}")]
async fn the_sign_in_page_is_open_to_go_back_to(world: &mut WebWorld, go_back: String) {
    open(world, Some(&go_back)).await;
}

// A control character cannot be written in a scenario's words, so the scenario says what it is
// and the step puts it in: browsers strip them from an address before reading it, which is the
// whole of why they are refused.
#[given(expr = "the sign in page is open, to go back to a slash, a tab, and {string}")]
async fn the_sign_in_page_is_open_to_go_back_to_a_slash_a_tab_and(
    world: &mut WebWorld,
    rest: String,
) {
    open(world, Some(&format!("/\t{rest}"))).await;
}

#[given(expr = "the sign in page is open, to go back to a slash, a line break, and {string}")]
async fn the_sign_in_page_is_open_to_go_back_to_a_slash_a_line_break_and(
    world: &mut WebWorld,
    rest: String,
) {
    open(world, Some(&format!("/\n{rest}"))).await;
}

#[given(expr = "the sign in page is open, to go back to {string}, a tab, and {string}")]
async fn the_sign_in_page_is_open_to_go_back_to_a_tab_and(
    world: &mut WebWorld,
    path: String,
    rest: String,
) {
    open(world, Some(&format!("{path}\t{rest}"))).await;
}

// Another browser context, with a header saying the request was forwarded from somewhere else,
// which the scenarios' application is told to believe.
#[given("the sign in page is open from another IP address")]
async fn the_sign_in_page_is_open_from_another_ip_address(world: &mut WebWorld) {
    telling(world, "x-forwarded-for", "198.51.100.7").await;
    open(world, None).await;
}

// Where the reader ended up ------------------------------------------------------------------

#[then(expr = "the reader is taken to {string}")]
async fn the_reader_is_taken_to(world: &mut WebWorld, path: String) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), path);
}

const FORGOT_PASSWORD_PAGE: &str = r#"a[href="/account/forgot-password"]"#;
const SUBMIT_BUTTON: &str = r#"section.dialog .dialog-buttons button[type="submit"]"#;
const REGISTER_PAGE: &str = r#"a[href="/account/register"]"#;
const DIALOG_BUTTONS: &str = "section.dialog .dialog-buttons :is(a, button)";

fn forgot_password_button() -> String {
    format!("{DIALOG} .dialog-buttons {FORGOT_PASSWORD_PAGE}")
}

fn register_button() -> String {
    format!("{DIALOG} .dialog-buttons {REGISTER_PAGE}")
}

/// Whether `selector` is drawn as a button, by its class.
async fn assert_drawn_as_a_button(world: &WebWorld, selector: &str) {
    let classes = world
        .page()
        .locator(selector)
        .get_attribute("class")
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        regex::Regex::new(r"\bbutton\b")
            .expect("the pattern")
            .is_match(&classes),
        "It is not drawn as a button."
    );
}

async fn says(world: &WebWorld, selector: &str) -> String {
    let shown = world
        .page()
        .locator(selector)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be read: {failure}"));
    unmarked(&shown).trim().to_owned()
}

/// Presses `selector`, and waits for the page it leads to to load. Waited for as the press is
/// made, so that the page that loads is the one it leads to.
async fn pressed_and_arrived(world: &WebWorld, selector: &str) {
    let page = world.page();
    let arrived = page
        .expect_event("load", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be watched: {failure}"));
    page.locator(selector)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be pressed: {failure}"));
    arrived
        .wait()
        .await
        .unwrap_or_else(|failure| panic!("No page loaded: {failure}"));
}

#[then("the dialog's buttons include one to the forgot password page")]
async fn the_dialogs_buttons_include_one_to_the_forgot_password_page(world: &mut WebWorld) {
    assert_drawn_as_a_button(world, &forgot_password_button()).await;
}

#[then(expr = "the forgot password button says {string}")]
async fn the_forgot_password_button_says(world: &mut WebWorld, said: String) {
    assert_eq!(says(world, &forgot_password_button()).await, said);
}

#[then("the forgot password button looks like a button other than the submit button")]
async fn the_forgot_password_button_looks_like_a_button_other_than_the_submit_button(
    world: &mut WebWorld,
) {
    let drawn = drawn_beside_a_button(world, &forgot_password_button())
        .await
        .expect("There is no forgot password button.");
    assert_eq!(drawn.it, drawn.a_button);
}

#[when("the forgot password button is pressed")]
async fn the_forgot_password_button_is_pressed(world: &mut WebWorld) {
    pressed_and_arrived(world, &forgot_password_button()).await;
}

// Once, so that a link left beneath the form beside the button would show.
#[then("the page links to the register page once")]
async fn the_page_links_to_the_register_page_once(world: &mut WebWorld) {
    let count = world
        .page()
        .locator(format!("main {REGISTER_PAGE}"))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The links could not be counted: {failure}"));
    assert_eq!(count, 1);
}

#[then("the dialog's buttons include one to the register page")]
async fn the_dialogs_buttons_include_one_to_the_register_page(world: &mut WebWorld) {
    assert_drawn_as_a_button(world, &register_button()).await;
}

#[then(expr = "the register button says {string}")]
async fn the_register_button_says(world: &mut WebWorld, said: String) {
    assert_eq!(says(world, &register_button()).await, said);
}

#[then("the register button looks like a button other than the submit button")]
async fn the_register_button_looks_like_a_button_other_than_the_submit_button(
    world: &mut WebWorld,
) {
    let drawn = drawn_beside_a_button(world, &register_button())
        .await
        .expect("There is no register button.");
    assert_eq!(drawn.it, drawn.a_button);
}

// The register page asks for scripting, and sends a reader without it away to be told so; a
// scenario that goes on to it from here has it switched on.
#[given("the sign in page is open with scripting on")]
async fn the_sign_in_page_is_open_with_scripting_on(world: &mut WebWorld) {
    with_scripting(world, None).await;
    open(world, None).await;
}

#[when("the register button is pressed")]
async fn the_register_button_is_pressed(world: &mut WebWorld) {
    pressed_and_arrived(world, &register_button()).await;
}

// Stacked: read from the top, in the order the markup gives them, which is the order they are
// read out and tabbed through in.

async fn in_order(world: &WebWorld) -> Vec<String> {
    let buttons = world
        .page()
        .locator(DIALOG_BUTTONS)
        .all()
        .await
        .unwrap_or_else(|failure| panic!("The buttons could not be found: {failure}"));
    let mut found = Vec::new();
    for button in buttons {
        let kind = button
            .get_attribute("type")
            .await
            .unwrap_or_else(|failure| panic!("A button could not be read: {failure}"));
        found.push(if kind.as_deref() == Some("submit") {
            "submit".to_owned()
        } else {
            button
                .get_attribute("href")
                .await
                .unwrap_or_else(|failure| panic!("A button could not be read: {failure}"))
                .unwrap_or_default()
        });
    }
    found
}

async fn box_of(world: &WebWorld, selector: &str) -> BoundingBox {
    world
        .page()
        .locator(selector)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("Nothing on the page matches {selector}."))
}

#[then("the forgot password button comes after the submit button")]
async fn the_forgot_password_button_comes_after_the_submit_button(world: &mut WebWorld) {
    let order = in_order(world).await;
    let submit = order.iter().position(|button| button == "submit");
    let forgot = order
        .iter()
        .position(|button| button == "/account/forgot-password");
    let (Some(submit), Some(forgot)) = (submit, forgot) else {
        panic!("The buttons are {}.", order.join(", "));
    };
    assert!(forgot > submit, "The buttons are {}.", order.join(", "));
}

#[then("the register button is the last of the dialog's buttons")]
async fn the_register_button_is_the_last_of_the_dialogs_buttons(world: &mut WebWorld) {
    assert_eq!(
        in_order(world).await.last().map(String::as_str),
        Some("/account/register")
    );
}

#[then("the forgot password button is beneath the submit button")]
async fn the_forgot_password_button_is_beneath_the_submit_button(world: &mut WebWorld) {
    let submit = box_of(world, SUBMIT_BUTTON).await;
    let forgot = box_of(world, &forgot_password_button()).await;
    assert!(
        forgot.y >= submit.y + submit.height - 0.5,
        "The forgot password button does not start beneath the submit button."
    );
}

#[then("the register button is beneath the forgot password button")]
async fn the_register_button_is_beneath_the_forgot_password_button(world: &mut WebWorld) {
    let forgot = box_of(world, &forgot_password_button()).await;
    let register = box_of(world, &register_button()).await;
    assert!(
        register.y >= forgot.y + forgot.height - 0.5,
        "The register button does not start beneath the forgot password button."
    );
}

#[then(expr = "the dialog says {string}")]
async fn the_dialog_says(world: &mut WebWorld, words: String) {
    let said = world
        .page()
        .locator(".dialog-problems")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The problems could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(unmarked(&said).trim(), words);
}
