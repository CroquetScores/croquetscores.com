//! The page for asking to take over the site (`in_case_of_emergency.feature`), in a real browser.
//! The words are read with the test locale's marks taken off, since what is asked is what the page
//! says and not which phrases it came from. The TypeScript was
//! `specs/web/admin/in-case-of-emergency/inCaseOfEmergency.steps.ts`.
use cucumber::{given, then, when};
use jiff::Timestamp;
use playwright_rs::Locator;
use playwright_rs::protocol::{FulfillOptions, WaitForOptions, WaitForState};
use regex::Regex;
use serde_json::json;

use crate::support::control::{all_emails, site_now};
use crate::support::languages::unmarked;
use crate::support::modal_dialog::dialog_of;
use crate::support::page_reads::count_of;
use crate::support::site::site_told;
use crate::support::world::WebWorld;

/// The address of the page this feature names, by what a reader would call it.
///
/// # Panics
///
/// Where there is no page called `page`.
fn address_of(page: &str) -> &'static str {
    match page {
        "in case of emergency" => "/admin/in-case-of-emergency",
        _ => panic!("There is no page called \"{page}\"."),
    }
}

fn answer_of(world: &WebWorld) -> Locator {
    world.page().locator("#field-message")
}

fn send_button_of(world: &WebWorld) -> Locator {
    world.page().locator("main form .button-submit")
}

/// Waits for `found` to be on the page and shown.
///
/// # Panics
///
/// Where it never is, saying it is `what`.
async fn shown(found: &Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not on the page: {failure}"));
}

/// What `found` says, with the test locale's marks taken off and the space around it trimmed.
///
/// # Panics
///
/// Where it cannot be read.
async fn words_of(found: &Locator) -> String {
    unmarked(
        found
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
            .trim(),
    )
}

/// Who the scenario says holds the site's passwords, kept so that what was queued can be asked of
/// each.
struct Contacts(Vec<String>);

// One step for the application's scenarios and for this one: said to an application the scenario
// stood up it tells that, and otherwise the site the browser is served is made with them. A
// setting of the site, read when it is built, so it is said before the site is served.
#[given(expr = "the emergency contacts are at {string} and {string}")]
async fn the_emergency_contacts_are_at(world: &mut WebWorld, first: String, second: String) {
    let both = format!("{first},{second}");
    world.keep(Contacts(vec![first, second]));
    world.base_url = site_told(&[("EMERGENCY_CONTACT_EMAIL_ADDRESSES", &both)])
        .await
        .base_url;
}

async fn open_page(world: &WebWorld, page: &str) {
    world
        .page()
        .goto(&format!("{}{}", world.base_url, address_of(page)), None)
        .await
        .unwrap_or_else(|failure| panic!("The page {page} did not open: {failure}"));
}

#[given(expr = "the page {string} is open")]
async fn the_page_is_open(world: &mut WebWorld, page: String) {
    open_page(world, &page).await;
    shown(&answer_of(world), "The answer").await;
}

#[when(expr = "the page {string} is opened")]
async fn the_page_is_opened(world: &mut WebWorld, page: String) {
    open_page(world, &page).await;
}

#[given(expr = "the administrator is called {string} at {string}")]
async fn the_administrator_is_called_at(world: &mut WebWorld, name: String, email_address: String) {
    world.base_url = site_told(&[
        ("ADMINISTRATOR_EMAIL_FROM_NAME", &name),
        ("ADMINISTRATOR_EMAIL_ADDRESS", &email_address),
    ])
    .await
    .base_url;
}

fn box_of(world: &WebWorld) -> Locator {
    world.page().locator("label:has(input[type=checkbox])")
}

#[then(expr = "the box {string} is on the page")]
async fn the_box_is_on_the_page(world: &mut WebWorld, words: String) {
    shown(&box_of(world), "The box").await;
    assert_eq!(words_of(&box_of(world)).await, words);
}

#[then(expr = "the name in the box links to {string}")]
async fn the_name_in_the_box_links_to(world: &mut WebWorld, address: String) {
    let link = box_of(world).locator("a");
    shown(&link, "The link in the box").await;
    let href = link
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"));
    assert_eq!(href.as_deref(), Some(address.as_str()));
}

#[then("the box is not ticked")]
async fn the_box_is_not_ticked(world: &mut WebWorld) {
    shown(&box_of(world), "The box").await;
    let ticked = box_of(world)
        .locator("input")
        .is_checked()
        .await
        .unwrap_or_else(|failure| panic!("The box could not be looked at: {failure}"));
    assert!(!ticked, "The box is ticked.");
}

#[given("the box is ticked")]
async fn the_box_is_ticked(world: &mut WebWorld) {
    box_of(world)
        .locator("input")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The box could not be ticked: {failure}"));
}

fn warning_of(world: &WebWorld) -> Locator {
    world.page().locator(".emergency-warning")
}

#[then(expr = "the warning {string} is on the page")]
async fn the_warning_is_on_the_page(world: &mut WebWorld, warning: String) {
    let shown_warning = warning_of(world);
    shown(&shown_warning, "The warning").await;
    assert_eq!(words_of(&shown_warning).await, warning);
}

#[then("the warning is above everything else on the page")]
async fn the_warning_is_above_everything_else_on_the_page(world: &mut WebWorld) {
    let shown_warning = warning_of(world);
    shown(&shown_warning, "The warning").await;
    // The page is a stack of what it holds, top to bottom, and the warning is the first of them.
    let before = count_of(
        &shown_warning.locator("xpath=preceding-sibling::*"),
        "It could not be counted",
    )
    .await;
    assert_eq!(before, 0, "{before} things come before the warning.");
}

#[then(expr = "the question {string} is on the page")]
async fn the_question_is_on_the_page(world: &mut WebWorld, question: String) {
    let label = world.page().locator(".field label").first();
    shown(&label, "The question").await;
    assert_eq!(words_of(&label).await, question);
}

#[then(expr = "the button {string} is on the page")]
async fn the_button_is_on_the_page(world: &mut WebWorld, name: String) {
    shown(&send_button_of(world), "The button to send").await;
    assert_eq!(words_of(&send_button_of(world)).await, name);
}

// What a second tab is: a page opened before the first asking was sent, which was told they could
// ask. The site would say otherwise now, so it is made to say what it said then.
#[given("the page is told they may ask now")]
async fn the_page_is_told_they_may_ask_now(world: &mut WebWorld) {
    world
        .page()
        .route("**/api/site/emergency-access", |route| async move {
            if route.request().method() == "GET" {
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .json(&json!({ "waitUntil": null }))?
                            .build(),
                    )
                    .await
            } else {
                route.continue_(None).await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}

#[then("the page tells them loudly to wait")]
async fn the_page_tells_them_loudly_to_wait(world: &mut WebWorld) {
    let wait = world.page().locator("[data-wait]");
    shown(&wait, "Nothing telling them to wait").await;
    let said = words_of(&wait).await;
    let loudly =
        Regex::new(r"^YOU HAVE ALREADY ASKED\. YOU MUST WAIT UNTIL .+ BEFORE YOU CAN ASK AGAIN\.$")
            .expect("the pattern");
    assert!(loudly.is_match(&said), "The page says \"{said}\".");
}

#[then("the moment they must wait until is 48 hours from now")]
async fn the_moment_they_must_wait_until_is_48_hours_from_now(world: &mut WebWorld) {
    let wait = world.page().locator("[data-wait] time");
    shown(&wait, "The moment to wait until").await;
    let written = wait
        .get_attribute("datetime")
        .await
        .unwrap_or_else(|failure| panic!("The moment could not be read: {failure}"))
        .unwrap_or_default();
    let until: Timestamp = written
        .parse()
        .unwrap_or_else(|failure| panic!("\"{written}\" is not a moment: {failure}"));
    let now = site_now().await;
    #[expect(
        clippy::cast_precision_loss,
        reason = "two days in milliseconds is far within the whole numbers an f64 holds exactly"
    )]
    let hours = (until.as_millisecond() - now.as_millisecond()) as f64 / (60.0 * 60.0 * 1000.0);
    assert!(hours > 47.0 && hours <= 48.0, "{hours} hours from now.");
}

#[then("the page has no question and no button to send")]
async fn the_page_has_no_question_and_no_button_to_send(world: &mut WebWorld) {
    shown(
        &world.page().locator("[data-wait]"),
        "Nothing telling them to wait",
    )
    .await;
    assert_eq!(
        count_of(
            &world.page().locator(".field label"),
            "It could not be counted"
        )
        .await,
        0,
        "The page has a question."
    );
    assert_eq!(
        count_of(&send_button_of(world), "It could not be counted").await,
        0,
        "The page has a button to send."
    );
}

#[then("the page does not tell them to wait")]
async fn the_page_does_not_tell_them_to_wait(world: &mut WebWorld) {
    // Waited for the form, which is drawn once the site has said they may ask.
    shown(&send_button_of(world), "The button to send").await;
    assert_eq!(
        count_of(
            &world.page().locator("[data-wait]"),
            "It could not be counted"
        )
        .await,
        0,
        "The page tells them to wait."
    );
}

#[then("the question is no longer on the page")]
async fn the_question_is_no_longer_on_the_page(world: &mut WebWorld) {
    shown(
        &world.page().locator("[data-sent]"),
        "Nothing saying it was sent",
    )
    .await;
    assert_eq!(
        count_of(
            &world.page().locator(".field label"),
            "It could not be counted"
        )
        .await,
        0,
        "The page has a question."
    );
}

#[then("the button to send is no longer on the page")]
async fn the_button_to_send_is_no_longer_on_the_page(world: &mut WebWorld) {
    shown(
        &world.page().locator("[data-sent]"),
        "Nothing saying it was sent",
    )
    .await;
    assert_eq!(
        count_of(&send_button_of(world), "It could not be counted").await,
        0,
        "The page has a button to send."
    );
}

#[given(expr = "the answer {string} is typed")]
async fn the_answer_is_typed(world: &mut WebWorld, answer: String) {
    answer_of(world)
        .fill(&answer, None)
        .await
        .unwrap_or_else(|failure| panic!("The answer could not be typed: {failure}"));
}

/// Presses the button to send, once it says `name`.
///
/// # Panics
///
/// Where it says something else, or cannot be pressed.
async fn press_send(world: &WebWorld, name: &str) {
    assert_eq!(words_of(&send_button_of(world)).await, name);
    send_button_of(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be pressed: {failure}"));
}

// Pressing Send opens the dialog before anything is sent, so the step waits for it: what follows
// asks about the dialog or about what was not sent.
#[given(expr = "the button {string} is pressed")]
#[when(expr = "the button {string} is pressed")]
async fn the_button_is_pressed(world: &mut WebWorld, name: String) {
    press_send(world, &name).await;
    shown(&dialog_of(world), "The dialog").await;
}

// Nothing opens, so what is waited for is the page saying why.
#[when(expr = "the button {string} is pressed with the box not ticked")]
async fn the_button_is_pressed_with_the_box_not_ticked(world: &mut WebWorld, name: String) {
    press_send(world, &name).await;
    shown(&world.page().locator(".page-refused"), "Nothing refused").await;
}

#[then("a dialog asks whether to send")]
async fn a_dialog_asks_whether_to_send(world: &mut WebWorld) {
    shown(&dialog_of(world), "The dialog").await;
    assert_eq!(
        count_of(
            &dialog_of(world).locator(".dialog-buttons .button-submit"),
            "It could not be counted"
        )
        .await,
        1,
        "The dialog has no button to send with."
    );
}

/// Waits for the dialog to be gone.
///
/// # Panics
///
/// Where it stays.
async fn closed(world: &WebWorld) {
    dialog_of(world)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The dialog did not close: {failure}"));
}

// Cancel is the dialog's one button that is not its submit button.
#[when("the dialog is cancelled")]
async fn the_dialog_is_cancelled(world: &mut WebWorld) {
    dialog_of(world)
        .locator(".dialog-buttons button:not(.button-submit)")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be cancelled: {failure}"));
    closed(world).await;
}

// Closed once what it asked has been answered, whichever way: the page shows a refusal where what
// was typed is, so the dialog is not left over it.
#[given("the dialog is confirmed")]
#[when("the dialog is confirmed")]
async fn the_dialog_is_confirmed(world: &mut WebWorld) {
    dialog_of(world)
        .locator(".dialog-buttons .button-submit")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be confirmed: {failure}"));
    closed(world).await;
}

#[then(expr = "the answer typed is {string}")]
async fn the_answer_typed_is(world: &mut WebWorld, answer: String) {
    let typed = answer_of(world)
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The answer could not be read: {failure}"));
    assert_eq!(typed, answer);
}

#[then("the page says the message was sent")]
async fn the_page_says_the_message_was_sent(world: &mut WebWorld) {
    shown(
        &world.page().locator("[data-sent]"),
        "Nothing saying it was sent",
    )
    .await;
}

#[then(expr = "the answer is refused with {string}")]
async fn the_answer_is_refused_with(world: &mut WebWorld, code: String) {
    let refusal = world.page().locator(".field-message");
    shown(&refusal, "Nothing refusing the answer").await;
    let refused_with = refusal
        .get_attribute("data-refused")
        .await
        .unwrap_or_else(|failure| panic!("The refusal could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        refused_with.split(' ').any(|each| each == code),
        "The answer is refused with \"{refused_with}\"."
    );
}

// The words a refusal is said in, read and not only its code: the admin is sent words only for
// the codes it is told of (adminPage.ts), and one it is not told of is said as "Something went
// wrong on the site.", which has the right code.
async fn refusal_reads(world: &WebWorld, place: &str, words: &str) {
    let refusal = world.page().locator(place);
    shown(&refusal, "The refusal").await;
    assert_eq!(words_of(&refusal).await, words);
}

#[then(expr = "the refusal of the answer reads {string}")]
async fn the_refusal_of_the_answer_reads(world: &mut WebWorld, words: String) {
    refusal_reads(world, ".field-message", &words).await;
}

#[then(expr = "the refusal of the page reads {string}")]
async fn the_refusal_of_the_page_reads(world: &mut WebWorld, words: String) {
    refusal_reads(world, "[data-refused].page-refused", &words).await;
}

// What is waiting to be sent, as the application the scenario stood up has it or as the site the
// browser was served has it: one step for both, since "nothing was sent" is said the same of
// each. Only what the page sends: the confirmation the account the scenario made was queued with,
// as it was made, is not what is being asked about.
async fn waiting() -> Vec<(String, String)> {
    all_emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up && email.kind.starts_with("Email.Emergency"))
        .map(|email| (email.kind, email.to))
        .collect()
}

#[then("no email is queued")]
async fn no_email_is_queued(_world: &mut WebWorld) {
    let queued = waiting().await;
    assert!(queued.is_empty(), "Something is queued: {queued:?}");
}

#[then(expr = "the email {string} is queued for each emergency contact")]
async fn the_email_is_queued_for_each_emergency_contact(world: &mut WebWorld, kind: String) {
    let Contacts(named) = world
        .kept::<Contacts>()
        .expect("No emergency contacts were named.");
    let queued = waiting().await;
    for contact in named {
        let count = queued
            .iter()
            .filter(|(each, to)| *each == kind && to == contact)
            .count();
        assert_eq!(count, 1, "{kind} is not queued for {contact}.");
    }
}
