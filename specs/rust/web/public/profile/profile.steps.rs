//! The profile page, in a real browser, read as a reader reads it. The TypeScript is
//! `specs/web/public/profile/profile.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use url::Url;

use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const PROFILE: &str = "/account/profile";

// Scripting is off unless a step asks for it back, so opening the page with it off is the same
// opening, said all the same because it is what the scenario is about.
async fn open(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{PROFILE}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{PROFILE} would not open: {failure}"));
}

async fn text_of(found: &Locator) -> Option<String> {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

async fn texts_of_links(world: &WebWorld) -> Vec<String> {
    world
        .page()
        .locator("main a")
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The links could not be read: {failure}"))
}

#[given("the profile page is open")]
async fn the_profile_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the profile page is opened")]
async fn the_profile_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

#[when("the profile page is opened with scripting off")]
async fn the_profile_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

#[then("the profile page is shown")]
async fn the_profile_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), PROFILE);
    let heading = text_of(&world.page().locator("main h1"))
        .await
        .unwrap_or_default();
    assert_eq!(unmarked(&heading), words_for("profile.title"));
}

#[then(expr = "the profile shows the name {string}")]
async fn the_profile_shows_the_name(world: &mut WebWorld, name: String) {
    let shown = text_of(&world.page().locator("#profile-name")).await;
    assert_eq!(shown.as_deref().map(str::trim), Some(name.as_str()));
}

#[then(expr = "the profile shows the email address {string}")]
async fn the_profile_shows_the_email_address(world: &mut WebWorld, address: String) {
    let shown = text_of(&world.page().locator("#profile-email-address")).await;
    assert_eq!(shown.as_deref().map(str::trim), Some(address.as_str()));
}

// Found by where it goes, and then held to what it says, so that a link that went to the right
// page under the wrong words would show.
#[then(expr = "the profile links to {string} at {string}")]
async fn the_profile_links_to_at(world: &mut WebWorld, page: String, path: String) {
    let link = world.page().locator(format!(r#"main a[href="{path}"]"#));
    let count = link
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The links could not be read: {failure}"));
    assert_eq!(count, 1, "Nothing links to {path}.");
    let said = text_of(&link).await.unwrap_or_default();
    assert_eq!(unmarked(&said).trim(), page);
}

#[then(expr = "the profile does not link to {string}")]
async fn the_profile_does_not_link_to(world: &mut WebWorld, page: String) {
    let links = texts_of_links(world).await;
    assert!(
        !links.iter().any(|each| unmarked(each).trim() == page),
        "The profile links to {page}."
    );
}

#[then(expr = "the last page the profile links to is {string}")]
async fn the_last_page_the_profile_links_to_is(world: &mut WebWorld, page: String) {
    let links = texts_of_links(world).await;
    let last = links.last().map_or("", String::as_str);
    assert_eq!(unmarked(last).trim(), page);
}

/// The selectors of a value the profile shows, and of the label that names it.
struct Parts {
    label: &'static str,
    value: &'static str,
}

// Each value, and the label that names it, by the words a scenario uses for it.
fn parts_of(value: &str) -> Parts {
    match value {
        "name" => Parts {
            label: "#profile-name-label",
            value: "#profile-name",
        },
        "email address" => Parts {
            label: "#profile-email-address-label",
            value: "#profile-email-address",
        },
        _ => panic!("The profile shows no {value}."),
    }
}

#[then(regex = r#"^the label for the (name|email address) says "([^"]*)"$"#)]
async fn the_label_for_says(world: &mut WebWorld, value: String, said: String) {
    let shown = text_of(&world.page().locator(parts_of(&value).label))
        .await
        .unwrap_or_default();
    assert_eq!(unmarked(&shown).trim(), said);
}

// Read from what the browser drew, since bold is what the reader sees.
#[then(regex = r"^the label for the (name|email address) is bold$")]
async fn the_label_for_is_bold(world: &mut WebWorld, value: String) {
    let weight = world
        .page()
        .evaluate::<(), String>(
            &format!(
                "getComputedStyle(document.querySelector({})).fontWeight",
                serde_json::Value::from(parts_of(&value).label)
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The label's weight could not be read: {failure}"));
    assert!(
        weight.parse::<f64>().is_ok_and(|weight| weight >= 700.0),
        "The label is drawn at {weight}."
    );
}

// Beside it: starting on the same line, and to its right rather than beneath.
#[then(regex = r"^the (name|email address) is on the same row as its label$")]
async fn the_value_is_on_the_same_row_as_its_label(world: &mut WebWorld, value: String) {
    let parts = parts_of(&value);
    let label = world
        .page()
        .locator(parts.label)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The label could not be measured: {failure}"));
    let shown = world
        .page()
        .locator(parts.value)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The {value} could not be measured: {failure}"));
    let (Some(label), Some(shown)) = (label, shown) else {
        panic!("It is not drawn.");
    };
    assert!(
        (label.y - shown.y).abs() <= 1.0,
        "The label starts at {} and the {value} at {}.",
        label.y,
        shown.y
    );
    assert!(
        shown.x >= label.x + label.width - 0.5,
        "The {value} does not start to the right of its label."
    );
}
