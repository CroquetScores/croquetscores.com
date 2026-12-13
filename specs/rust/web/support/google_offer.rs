//! The offer to come in with Google, as a reader sees it and presses it. Here rather than beside
//! one feature, because the register page and the sign in page both make it, drawn the same way
//! and followed the same way, and what differs between them is only which offer is asked about.
//! The TypeScript harness's is `specs/web/support/googleOffer.ts`.
//!
//! Where a thing is drawn is Playwright's own `BoundingBox`, which is the TypeScript harness's
//! `Box` by another name: a box in Rust is something else.
use std::sync::{Arc, Mutex};

use playwright_rs::WaitUntil;
use playwright_rs::protocol::BoundingBox;
use regex::Regex;
use serde_json::json;
use url::Url;

use super::buttons::drawn_beside_a_button;
use super::evaluate_with::evaluate_with;
use super::languages::unmarked;
use super::words::words_for;
use super::world::WebWorld;

/// Where Google sends a reader back to.
pub const CALLBACK: &str = "/auth/google/callback";

const DIALOG: &str = "section.dialog";

fn title_bar() -> String {
    format!("{DIALOG} .dialog-title")
}

fn email_address_field() -> String {
    format!(r#"{DIALOG} label.field-box[for="field-emailAddress"]"#)
}

fn problems() -> String {
    format!("{DIALOG} .dialog-problems")
}

/// Where the one thing on the page `selector` matches is drawn.
///
/// # Panics
///
/// Where nothing on the page matches it, or it is not drawn.
pub async fn box_of(world: &WebWorld, selector: &str) -> BoundingBox {
    world
        .page()
        .locator(selector)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be found: {failure}"))
        .unwrap_or_else(|| panic!("Nothing on the page matches {selector}."))
}

// The words themselves, rather than the element around them: a paragraph runs the width of the
// dialog wherever its words sit in it, so only the words' own box can say whether they are
// centred. Found by what the reader sees, capitals and all, so a line whose words are drawn in
// capitals is found by them.
/// Where each line of the dialog that says `said`, and nothing more, has its words drawn.
///
/// # Panics
///
/// Where the page cannot be asked.
pub async fn lines_saying(world: &WebWorld, said: &str) -> Vec<BoundingBox> {
    evaluate_with(
        world.page(),
        r"({ said, within }) =>
          [...document.querySelectorAll(within)]
            .filter((each) => each instanceof HTMLElement && each.children.length === 0 && each.innerText.trim() === said)
            .map((each) => {
              const words = document.createRange();
              words.selectNodeContents(each);
              const { x, y, width, height } = words.getBoundingClientRect();
              return { x, y, width, height };
            })",
        &json!({ "said": said, "within": format!("{DIALOG} *") }),
    )
    .await
}

/// Where the one line of the dialog that says `said` has its words drawn.
///
/// # Panics
///
/// Where no line of the dialog says it, or more than one does.
pub async fn line_saying(world: &WebWorld, said: &str) -> BoundingBox {
    let mut found = lines_saying(world, said).await;
    assert_eq!(
        found.len(),
        1,
        "{} lines in the dialog say {said}.",
        found.len()
    );
    found.remove(0)
}

/// How many offers `offer` matches.
///
/// # Panics
///
/// Where the page cannot be asked.
pub async fn offer_count(world: &WebWorld, offer: &str) -> usize {
    world
        .page()
        .locator(offer)
        .count()
        .await
        .expect("the offers counted")
}

/// That the offer is a button, by its class.
///
/// # Panics
///
/// Where it is not.
pub async fn offer_is_a_button(world: &WebWorld, offer: &str) {
    let classes = world
        .page()
        .locator(offer)
        .get_attribute("class")
        .await
        .expect("the offer's classes read")
        .unwrap_or_default();
    assert!(
        Regex::new(r"\bbutton\b")
            .expect("the pattern")
            .is_match(&classes),
        "The offer is not a button."
    );
}

/// That the offer is drawn as a button beside it is.
///
/// # Panics
///
/// Where it is drawn otherwise, or there is no offer or no row of buttons.
pub async fn offer_looks_like_a_button(world: &WebWorld, offer: &str) {
    let drawn = drawn_beside_a_button(world, offer)
        .await
        .unwrap_or_else(|| panic!("There is no offer, or no row of buttons."));
    assert_eq!(drawn.it, drawn.a_button);
}

/// That the offer carries Google's mark, which is the G in its four colours, so it is known by
/// them.
///
/// # Panics
///
/// Where its picture is drawn in other colours.
pub async fn offer_carries_googles_icon(world: &WebWorld, offer: &str) {
    let mut fills = Vec::new();
    for path in world
        .page()
        .locator(format!("{offer} svg path"))
        .all()
        .await
        .expect("the picture's paths found")
    {
        fills.push(
            path.get_attribute("fill")
                .await
                .expect("a path's colour read")
                .unwrap_or_default()
                .to_uppercase(),
        );
    }
    fills.sort();
    assert_eq!(fills, ["#34A853", "#4285F4", "#EA4335", "#FBBC05"]);
}

/// That the offer is in the dialog.
///
/// # Panics
///
/// Where it is not, or is there more than once.
pub async fn offer_is_in_the_dialog(world: &WebWorld, offer: &str) {
    assert_eq!(
        world
            .page()
            .locator(format!("{DIALOG} {offer}"))
            .count()
            .await
            .expect("the offers counted"),
        1
    );
}

/// That the offer starts beneath the dialog's title bar.
///
/// # Panics
///
/// Where it starts higher.
pub async fn offer_is_beneath_the_title_bar(world: &WebWorld, offer: &str) {
    let bar = box_of(world, &title_bar()).await;
    let button = box_of(world, offer).await;
    assert!(
        button.y >= bar.y + bar.height - 0.5,
        "The offer does not start beneath the title bar."
    );
}

/// That the offer ends above the email address field.
///
/// # Panics
///
/// Where it ends lower.
pub async fn offer_is_above_the_email_address_field(world: &WebWorld, offer: &str) {
    let button = box_of(world, offer).await;
    let field = box_of(world, &email_address_field()).await;
    assert!(
        button.y + button.height <= field.y + 0.5,
        "The offer does not end above the email address field."
    );
}

/// That the offer is as wide as the email address field.
///
/// # Panics
///
/// Where it is wider or narrower.
pub async fn offer_is_as_wide_as_the_email_address_field(world: &WebWorld, offer: &str) {
    let button = box_of(world, offer).await;
    let field = box_of(world, &email_address_field()).await;
    assert!(
        (button.width - field.width).abs() <= 0.5,
        "The offer is {} pixels wide and the field {}.",
        button.width,
        field.width
    );
}

/// That what is said above the fields says the words named `code`, and ends above the offer.
///
/// # Panics
///
/// Where it says otherwise, or ends lower.
pub async fn message_is_above_the_offer(world: &WebWorld, code: &str, offer: &str) {
    let words = words_for(code);
    let said = world
        .page()
        .locator(problems())
        .text_content()
        .await
        .unwrap_or_else(|failure| {
            panic!("What is said above the fields could not be read: {failure}")
        });
    assert!(
        unmarked(said.as_deref().unwrap_or_default()).contains(words),
        "Above the fields says {said:?}."
    );
    let message = box_of(world, &problems()).await;
    let button = box_of(world, offer).await;
    assert!(
        message.y + message.height <= button.y + 0.5,
        "The message does not end above the offer."
    );
}

/// That the one line of the dialog saying `said` starts beneath the offer.
///
/// # Panics
///
/// Where it starts higher, or is not one line.
pub async fn line_is_beneath_the_offer(world: &WebWorld, said: &str, offer: &str) {
    let button = box_of(world, offer).await;
    let line = line_saying(world, said).await;
    assert!(
        line.y >= button.y + button.height - 0.5,
        "{said} does not start beneath the offer."
    );
}

/// Every way back from Google the reader's browser was sent along since the offer was last
/// pressed, so that a scenario can follow one again. Shared with what the browser is listened to
/// with, which adds to it as each arrives.
#[derive(Clone, Default)]
struct WaysBack(Arc<Mutex<Vec<String>>>);

/// Every way back from Google the reader's browser was sent along since the offer was last
/// pressed.
///
/// # Panics
///
/// Never: the list is only ever held for a moment.
pub fn ways_back_followed(world: &WebWorld) -> Vec<String> {
    world
        .kept::<WaysBack>()
        .map_or_else(Vec::new, |WaysBack(followed)| {
            followed.lock().expect("the ways back").clone()
        })
}

/// Presses the offer as a reader presses it, and follows it wherever it leads: to the stand-in,
/// back here, and on to wherever the site sends the reader then.
///
/// # Panics
///
/// Where the offer cannot be pressed, or the page it leads to does not load.
pub async fn press_the_offer(world: &mut WebWorld, offer: &str) {
    let followed = WaysBack::default();
    world.keep(followed.clone());
    // The browser goes on being listened to after this, as the TypeScript harness's does; what it
    // hears is kept in this pressing's own list, which the next pressing replaces.
    let WaysBack(heard) = followed;
    world
        .page()
        .on_request(move |request| {
            let heard = heard.clone();
            async move {
                let url = request.url();
                if Url::parse(&url).is_ok_and(|at| at.path() == CALLBACK) {
                    heard.lock().expect("the ways back").push(url);
                }
                Ok(())
            }
        })
        .await
        .expect("the browser listened to");
    let page = world.page();
    // The page loaded at the end of the redirects, which is the only one of them a browser
    // commits: waiting for an address instead would be satisfied by the page the offer is on
    // before anything had happened, and the scenario would go on while the way back was still
    // arriving.
    let arrived = page
        .expect_event("load", None)
        .await
        .expect("a page to load");
    page.locator(offer)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The offer could not be pressed: {failure}"));
    arrived
        .wait()
        .await
        .unwrap_or_else(|failure| panic!("No page loaded: {failure}"));
    // And what the page it landed on asks for itself, which the admin does as it starts. Each of
    // those requests carries the session cookie and brings it back renewed, so one still on its
    // way when a scenario then signs the reader out would sign them back in again when it arrived.
    page.wait_for_load_state(Some(WaitUntil::NetworkIdle))
        .await
        .unwrap_or_else(|failure| panic!("The page never fell quiet: {failure}"));
}
