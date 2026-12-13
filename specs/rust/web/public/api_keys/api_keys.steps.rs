//! The API keys page, in a real browser. A label is typed as a reader types it, the box for
//! writing is ticked, and the dialog submitted by its button. The TypeScript steps are
//! `specs/web/public/api-keys/apiKeys.steps.ts`.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{FilterOptions, SelectOption, WaitForOptions};
use serde::Deserialize;
use url::Url;

use crate::support::browser::with_scripting;
use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const API_KEYS: &str = "/account/api-keys";
const ADD_KEY: &str = "/account/api-keys/new";
// The dialog a label is typed into: the page of its own, or the one laid over the list where
// there is scripting.
const DIALOG: &str = ":is(section.dialog, #api-key-dialog)";
const OVER: &str = "dialog.modal-dialog";

async fn go_to(world: &WebWorld, path: &str) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

async fn open(world: &WebWorld) {
    go_to(world, API_KEYS).await;
}

async fn open_add_key(world: &WebWorld) {
    go_to(world, ADD_KEY).await;
}

/// The text of `found`, or nothing where it has none.
async fn text_of(found: &Locator) -> String {
    found
        .text_content()
        .await
        .expect("the text read")
        .unwrap_or_default()
}

/// Presses `selector`, and waits for whatever page it leads to to load.
async fn pressed_and_loaded(world: &WebWorld, selector: &str) {
    world
        .page()
        .locator(selector)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be pressed: {failure}"));
    loaded(world).await;
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

async fn asked_of_the_page<T: serde::de::DeserializeOwned>(
    world: &WebWorld,
    expression: &str,
) -> T {
    world
        .page()
        .evaluate::<(), T>(expression, None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

#[given("the Add Key page is open")]
async fn the_add_key_page_is_open(world: &mut WebWorld) {
    open_add_key(world).await;
}

#[when("the Add Key page is opened")]
async fn the_add_key_page_is_opened(world: &mut WebWorld) {
    open_add_key(world).await;
}

#[when("the Add Key link is followed")]
async fn the_add_key_link_is_followed(world: &mut WebWorld) {
    pressed_and_loaded(world, "#api-keys-add").await;
}

#[then(expr = "the page links to Add Key at {string}")]
async fn the_page_links_to_add_key_at(world: &mut WebWorld, path: String) {
    let link = world.page().locator("#api-keys-add");
    assert_eq!(unmarked(&text_of(&link).await), words_for("apiKeys.add"));
    assert_eq!(
        link.get_attribute("href").await.expect("the link read"),
        Some(path)
    );
}

#[then("Add Key is drawn as a button")]
async fn add_key_is_drawn_as_a_button(world: &mut WebWorld) {
    let classes = world
        .page()
        .locator("#api-keys-add")
        .get_attribute("class")
        .await
        .expect("the link read")
        .unwrap_or_default();
    assert!(
        classes.split(' ').any(|class| class == "button"),
        "It is drawn as {classes}."
    );
}

#[then("the page has no dialog")]
async fn the_page_has_no_dialog(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator("section.dialog")
            .count()
            .await
            .expect("the dialogs counted"),
        0
    );
}

// A dialog laid over the page is open when the browser says it is modal.
fn is_open(id: &str) -> String {
    format!(r#"document.getElementById("{id}").matches(":modal")"#)
}

#[then("no dialog is open")]
async fn no_dialog_is_open(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(format!("{OVER}[open]"))
            .count()
            .await
            .expect("the dialogs counted"),
        0
    );
}

#[given("Add Key is pressed")]
#[when("Add Key is pressed")]
async fn add_key_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("#api-keys-add")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Add Key could not be pressed: {failure}"));
    world
        .page()
        .locator(format!("{OVER}[open]"))
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No dialog opened: {failure}"));
}

#[when("Cancel is pressed in the dialog over the list")]
async fn cancel_is_pressed_in_the_dialog_over_the_list(world: &mut WebWorld) {
    world
        .page()
        .locator(format!("{OVER}[open] .dialog-cancel"))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Cancel could not be pressed: {failure}"));
}

#[then("the dialog over the list asks for a label")]
async fn the_dialog_over_the_list_asks_for_a_label(world: &mut WebWorld) {
    assert!(
        asked_of_the_page::<bool>(world, &is_open("api-key-dialog")).await,
        "The dialog over the list is not open."
    );
    assert!(
        world
            .page()
            .locator(r#"#api-key-dialog input[name="label"]"#)
            .is_visible()
            .await
            .expect("the field read"),
        "The dialog does not show a field for a label."
    );
}

#[then(expr = "the dialog over the list says {string}")]
async fn the_dialog_over_the_list_says(world: &mut WebWorld, said: String) {
    assert!(
        asked_of_the_page::<bool>(world, &is_open("api-key-dialog")).await,
        "The dialog over the list is not open."
    );
    let message = text_of(&world.page().locator("#api-key-dialog .field-message")).await;
    assert_eq!(unmarked(&message).trim(), said);
}

#[then("the dialog asks for a label")]
async fn the_dialog_asks_for_a_label(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(format!(r#"{DIALOG} input[name="label"]"#))
            .count()
            .await
            .expect("the fields counted"),
        1
    );
}

#[given("the API keys page is open")]
async fn the_api_keys_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[given("the API keys page is opened")]
#[when("the API keys page is opened")]
async fn the_api_keys_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[when("the API keys page is opened with scripting off")]
async fn the_api_keys_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

#[then("the API keys page is shown")]
async fn the_api_keys_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), API_KEYS);
    let title = unmarked(&text_of(&world.page().locator("h1").first()).await);
    assert_eq!(title, words_for("apiKeys.title"));
}

async fn type_label(world: &WebWorld, label: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="label"]"#))
        .fill(label, None)
        .await
        .unwrap_or_else(|failure| panic!("The label could not be typed: {failure}"));
}

#[given(expr = "the label {string} is typed")]
async fn the_label_is_typed(world: &mut WebWorld, label: String) {
    type_label(world, &label).await;
}

#[given(expr = "a label of {int} letters is typed")]
async fn a_label_of_letters_is_typed(world: &mut WebWorld, letters: usize) {
    type_label(world, &"k".repeat(letters)).await;
}

#[given("the box for writing is ticked")]
async fn the_box_for_writing_is_ticked(world: &mut WebWorld) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="write"]"#))
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The box could not be ticked: {failure}"));
}

async fn new_key(world: &WebWorld) -> Option<String> {
    world
        .page()
        .locator("#api-key-new")
        .text_content()
        .await
        .expect("the key read")
}

// What the key made is: shown once, as the page that answers the form shows it.
#[then("the page shows a new key")]
async fn the_page_shows_a_new_key(world: &mut WebWorld) {
    let key = new_key(world).await;
    assert!(
        key.as_ref()
            .is_some_and(|key| key.starts_with("cs_") && key.chars().count() > 40),
        "The page shows {key:?}."
    );
}

#[then("the page shows no new key")]
async fn the_page_shows_no_new_key(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator("#api-key-new")
            .count()
            .await
            .expect("the keys counted"),
        0
    );
}

// The list does not hold the key itself, which the site has no copy of.
#[then("the list does not carry the new key")]
async fn the_list_does_not_carry_the_new_key(world: &mut WebWorld) {
    let key = new_key(world).await.expect("The page shows no new key.");
    let list = text_of(&world.page().locator("#api-keys")).await;
    assert!(!list.contains(&key), "The list carries the new key.");
}

#[then("the page says there are no keys")]
async fn the_page_says_there_are_no_keys(world: &mut WebWorld) {
    let said = unmarked(&text_of(&world.page().locator("#api-keys-none")).await);
    assert_eq!(said, words_for("apiKeys.none"));
}

#[then(expr = "the page lists {int} key")]
async fn the_page_lists_key(world: &mut WebWorld, count: usize) {
    assert_eq!(
        world
            .page()
            .locator("#api-keys li")
            .count()
            .await
            .expect("the keys counted"),
        count
    );
}

const ORDINALS: [&str; 3] = ["first", "second", "third"];

/// Where `place` is in the list, counted from one.
///
/// # Panics
///
/// Where `place` is not a place in the list.
fn counted(place: &str) -> usize {
    ORDINALS
        .iter()
        .position(|each| *each == place)
        .unwrap_or_else(|| panic!("{place} is not a place in the list."))
        + 1
}

fn key_on_page(world: &WebWorld, place: &str) -> Locator {
    world.page().locator(format!("#api-key-{}", counted(place)))
}

async fn said_of(world: &WebWorld, place: &str, part: &str) -> String {
    unmarked(&text_of(&key_on_page(world, place).locator(part)).await)
}

#[then(expr = "the {word} key on the page is labelled {string}")]
async fn the_key_on_the_page_is_labelled(world: &mut WebWorld, place: String, label: String) {
    assert_eq!(said_of(world, &place, ".api-key-label").await, label);
}

#[then(expr = "the {word} key on the page may only read")]
async fn the_key_on_the_page_may_only_read(world: &mut WebWorld, place: String) {
    assert_eq!(
        said_of(world, &place, ".api-key-scope").await,
        words_for("apiKeys.mayRead")
    );
}

#[then(expr = "the {word} key on the page may read and write")]
async fn the_key_on_the_page_may_read_and_write(world: &mut WebWorld, place: String) {
    assert_eq!(
        said_of(world, &place, ".api-key-scope").await,
        words_for("apiKeys.mayReadAndWrite")
    );
}

fn trash_can(world: &WebWorld, place: &str) -> Locator {
    key_on_page(world, place).locator("a.api-key-revoke")
}

#[then(expr = "the {word} key on the page can be revoked")]
async fn the_key_on_the_page_can_be_revoked(world: &mut WebWorld, place: String) {
    assert_eq!(
        trash_can(world, &place)
            .count()
            .await
            .expect("the trash cans counted"),
        1
    );
}

#[given(expr = "the trash can of the {word} key is pressed")]
#[when(expr = "the trash can of the {word} key is pressed")]
async fn the_trash_can_of_the_key_is_pressed(world: &mut WebWorld, place: String) {
    trash_can(world, &place)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The trash can could not be pressed: {failure}"));
    loaded(world).await;
}

// Without scripting the trash can is a link to a page that asks.
#[then(expr = "the page asks whether to revoke the key {string}")]
async fn the_page_asks_whether_to_revoke_the_key(world: &mut WebWorld, label: String) {
    let asked = unmarked(&text_of(&world.page().locator(".notice")).await);
    assert!(asked.contains(&label), "The page asks {asked:?}.");
}

#[when("Cancel is followed")]
async fn cancel_is_followed(world: &mut WebWorld) {
    pressed_and_loaded(world, ".dialog-buttons a.button").await;
}

#[then(expr = "the dialog over the list asks whether to revoke the key {string}")]
async fn the_dialog_over_the_list_asks_whether_to_revoke_the_key(
    world: &mut WebWorld,
    label: String,
) {
    assert!(
        asked_of_the_page::<bool>(world, &is_open("api-key-revoke-dialog")).await,
        "The dialog over the list is not open."
    );
    assert_eq!(
        unmarked(
            &text_of(
                &world
                    .page()
                    .locator("#api-key-revoke-dialog .api-key-revoking")
            )
            .await
        ),
        label
    );
}

#[when("the revoke is confirmed in the dialog over the list")]
async fn the_revoke_is_confirmed_in_the_dialog_over_the_list(world: &mut WebWorld) {
    pressed_and_loaded(world, r#"#api-key-revoke-dialog button[type="submit"]"#).await;
}

#[when("the page that asks to revoke a key that is not theirs is opened")]
async fn the_page_that_asks_to_revoke_a_key_that_is_not_theirs_is_opened(world: &mut WebWorld) {
    go_to(world, &format!("{API_KEYS}/revoke?keyId=not-a-key")).await;
}

// The trash can is the first thing in the key's row, before its label, and has no words beside
// it: what it does is said to whoever cannot see it.
#[then(expr = "the {word} key on the page has a trash can before its label")]
async fn the_key_on_the_page_has_a_trash_can_before_its_label(world: &mut WebWorld, place: String) {
    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    struct Order {
        first_has_trash_can: bool,
        before_label: bool,
    }
    let at = counted(&place);
    let order: Order = asked_of_the_page(
        world,
        &format!(
            r#"(() => {{
              const row = document.getElementById("api-key-{at}");
              const first = row.firstElementChild;
              const label = row.querySelector(".api-key-label");
              return {{
                firstHasTrashCan: first.querySelector("svg.icon-trash-can") !== null,
                beforeLabel: (first.compareDocumentPosition(label) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0,
              }};
            }})()"#
        ),
    )
    .await;
    assert_eq!(
        order,
        Order {
            first_has_trash_can: true,
            before_label: true
        }
    );
}

#[then(expr = "the trash can of the {word} key has no words on it")]
async fn the_trash_can_of_the_key_has_no_words_on_it(world: &mut WebWorld, place: String) {
    assert_eq!(text_of(&trash_can(world, &place)).await.trim(), "");
}

#[then(expr = "the trash can of the {word} key is named Revoke")]
async fn the_trash_can_of_the_key_is_named_revoke(world: &mut WebWorld, place: String) {
    let named = trash_can(world, &place)
        .get_attribute("aria-label")
        .await
        .expect("the trash can read")
        .unwrap_or_default();
    assert_eq!(unmarked(&named), words_for("apiKeys.revoke"));
}

// Copying: the button is there only with scripting, beside the key it copies.
#[then("the copy button is shown beside the new key")]
async fn the_copy_button_is_shown_beside_the_new_key(world: &mut WebWorld) {
    assert!(
        world
            .page()
            .locator("#api-key-copy")
            .is_visible()
            .await
            .expect("the button read"),
        "The copy button is not shown."
    );
    let together: bool = asked_of_the_page(
        world,
        r#"(() => {
          const key = document.getElementById("api-key-new");
          const button = document.getElementById("api-key-copy");
          return key.parentElement === button.parentElement;
        })()"#,
    )
    .await;
    assert!(together, "The copy button is not beside the new key.");
}

#[then("the copy button is not shown")]
async fn the_copy_button_is_not_shown(world: &mut WebWorld) {
    assert!(
        !world
            .page()
            .locator("#api-key-copy")
            .is_visible()
            .await
            .expect("the button read"),
        "The copy button is shown."
    );
}

#[given("the browser allows the clipboard")]
async fn the_browser_allows_the_clipboard(world: &mut WebWorld) {
    world
        .context()
        .grant_permissions(&["clipboard-read", "clipboard-write"], None)
        .await
        .expect("the clipboard allowed");
}

#[when("the copy button is pressed")]
async fn the_copy_button_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("#api-key-copy")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The copy button could not be pressed: {failure}"));
}

#[then("the clipboard holds the new key")]
async fn the_clipboard_holds_the_new_key(world: &mut WebWorld) {
    let key = new_key(world).await;
    assert!(
        key.as_ref().is_some_and(|key| key.starts_with("cs_")),
        "The page shows {key:?}."
    );
    let held: String = asked_of_the_page(world, "navigator.clipboard.readText()").await;
    assert_eq!(Some(held), key);
}

// Waited for, since the clipboard answers after the press and the button then says so.
#[then("the copy button says Copied")]
async fn the_copy_button_says_copied(world: &mut WebWorld) {
    world
        .page()
        .locator("#api-key-copy")
        .filter(FilterOptions::default().has_text(words_for("apiKeys.copied")))
        .wait_for(WaitForOptions::builder().timeout(1500.0).build())
        .await
        .unwrap_or_else(|failure| panic!("The copy button never said Copied: {failure}"));
}

// The date a key was made: as year, month and day where there is no scripting to know the
// reader's region, and as the region writes it where there is.
fn date_of(world: &WebWorld, place: &str) -> Locator {
    key_on_page(world, place).locator(".api-key-made time")
}

#[then(expr = "the {word} key on the page was made on a date written as year, month and day")]
async fn the_key_on_the_page_was_made_on_a_date_written_as_year_month_and_day(
    world: &mut WebWorld,
    place: String,
) {
    let written = text_of(&date_of(world, &place)).await;
    let written = written.trim();
    assert!(
        regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$")
            .expect("the pattern")
            .is_match(written),
        "The date is written {written:?}."
    );
}

#[then(expr = "the {word} key on the page was made on a date written for {string}")]
async fn the_key_on_the_page_was_made_on_a_date_written_for(
    world: &mut WebWorld,
    place: String,
    region: String,
) {
    let moment = date_of(world, &place)
        .get_attribute("datetime")
        .await
        .expect("the date read")
        .expect("The date says no moment.");
    // Written for the region by the browser's own knowledge of how each region writes a date,
    // asked of it with the region named, as the TypeScript steps ask Node's: the crate has no
    // such knowledge of its own, and both are the same table of the world's regions.
    let expected: String = world
        .page()
        .evaluate(
            "({ moment, region }) => new Date(moment).toLocaleDateString(region)",
            Some(&serde_json::json!({ "moment": moment, "region": region })),
        )
        .await
        .expect("the date written for the region");
    assert_eq!(text_of(&date_of(world, &place)).await.trim(), expected);
}

#[given(expr = "the browser is set to the region {string}")]
async fn the_browser_is_set_to_the_region(world: &mut WebWorld, region: String) {
    with_scripting(world, Some(&region)).await;
}

// A heading has half a blank line beneath it: half a line of the page's own text, as tall as the
// lines the page is written in and not as tall as the heading's.
#[then("every heading on the page has half a blank line beneath it")]
async fn every_heading_on_the_page_has_half_a_blank_line_beneath_it(world: &mut WebWorld) {
    #[derive(Deserialize)]
    struct Beneath {
        name: String,
        gap: f64,
        line: f64,
    }
    let gaps: Vec<Beneath> = asked_of_the_page(
        world,
        r#"[...document.querySelectorAll(".api-keys-page :is(h1, h2, h3)")].map((each) => ({
          name: each.tagName,
          gap: each.nextElementSibling.getBoundingClientRect().top - each.getBoundingClientRect().bottom,
          line: parseFloat(getComputedStyle(document.body).lineHeight),
        }))"#,
    )
    .await;
    assert!(!gaps.is_empty(), "The page has no headings.");
    for Beneath { name, gap, line } in gaps {
        assert!(
            (gap - line / 2.0).abs() <= 1.0,
            "A {name} has {gap}px beneath it, not half a line of {}px.",
            line / 2.0
        );
    }
}

// A blank line is a line of the page's own text.
#[then("Add Key has a blank line above and below it")]
async fn add_key_has_a_blank_line_above_and_below_it(world: &mut WebWorld) {
    #[derive(Deserialize)]
    struct Margins {
        above: f64,
        below: f64,
        line: f64,
    }
    let margins: Margins = asked_of_the_page(
        world,
        r#"(() => {
          const style = getComputedStyle(document.querySelector(".api-keys-add"));
          return {
            above: parseFloat(style.marginTop),
            below: parseFloat(style.marginBottom),
            line: parseFloat(getComputedStyle(document.body).lineHeight),
          };
        })()"#,
    )
    .await;
    assert!(
        (margins.above - margins.line).abs() <= 1.0,
        "{}px above.",
        margins.above
    );
    assert!(
        (margins.below - margins.line).abs() <= 1.0,
        "{}px below.",
        margins.below
    );
}

// The green of the button that does what a form is for.
#[then("the copy button is green")]
async fn the_copy_button_is_green(world: &mut WebWorld) {
    let same: bool = asked_of_the_page(
        world,
        r#"(() => {
          const probe = document.createElement("span");
          probe.style.color = getComputedStyle(document.documentElement).getPropertyValue("--action");
          document.body.appendChild(probe);
          const green = getComputedStyle(probe).color;
          probe.remove();
          return getComputedStyle(document.getElementById("api-key-copy")).backgroundColor === green;
        })()"#,
    )
    .await;
    assert!(same, "The copy button is not green.");
}

#[then(expr = "the heading of the page says {string}")]
async fn the_heading_of_the_page_says(world: &mut WebWorld, heading: String) {
    assert_eq!(
        world
            .page()
            .locator("main h1")
            .first()
            .text_content()
            .await
            .expect("the heading read")
            .map(|said| said.trim().to_owned()),
        Some(heading)
    );
}

// What a key is limited to is asked in the dialog, on a page of its own or laid over the list,
// whichever there is.
fn asked(name: &str) -> String {
    format!("{DIALOG} #field-{name}")
}

#[then("the dialog offers no choice of tournament")]
async fn the_dialog_offers_no_choice_of_tournament(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(format!(r#"{DIALOG} input[name="limit"]"#))
            .count()
            .await
            .expect("the choices counted"),
        0
    );
}

async fn unmarked_texts(world: &WebWorld, selector: &str) -> Vec<String> {
    world
        .page()
        .locator(selector)
        .all_text_contents()
        .await
        .expect("the texts read")
        .iter()
        .map(|each| unmarked(each).trim().to_owned())
        .collect()
}

async fn choices(world: &WebWorld) -> Vec<String> {
    unmarked_texts(world, &format!("{DIALOG} .field-radios label")).await
}

#[then(expr = "the dialog offers the choice {string}")]
async fn the_dialog_offers_the_choice(world: &mut WebWorld, choice: String) {
    let offered = choices(world).await;
    assert!(offered.contains(&choice), "The dialog offers {offered:?}.");
}

#[given(expr = "the choice {string} is made")]
#[when(expr = "the choice {string} is made")]
async fn the_choice_is_made(world: &mut WebWorld, choice: String) {
    world
        .page()
        .locator(format!("{DIALOG} .field-radios label"))
        .filter(FilterOptions::default().has_text(choice.as_str()))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{choice} could not be chosen: {failure}"));
}

#[then(expr = "the choice {string} is the one made")]
async fn the_choice_is_the_one_made(world: &mut WebWorld, choice: String) {
    let made = text_of(
        &world
            .page()
            .locator(format!("{DIALOG} .field-radios input:checked + label")),
    )
    .await;
    assert_eq!(unmarked(&made).trim(), choice);
}

async fn field_shown(world: &WebWorld, name: &str) -> bool {
    world
        .page()
        .locator(asked(name))
        .is_visible()
        .await
        .expect("the field read")
}

#[then(expr = "the field {string} is shown")]
async fn the_field_is_shown(world: &mut WebWorld, name: String) {
    assert!(field_shown(world, &name).await, "{name} is not shown.");
}

#[then(expr = "the field {string} is not shown")]
async fn the_field_is_not_shown(world: &mut WebWorld, name: String) {
    assert!(!field_shown(world, &name).await, "{name} is shown.");
}

async fn options_of(world: &WebWorld, list: &str) -> Vec<String> {
    unmarked_texts(world, &format!("{list} option")).await
}

#[then(expr = "the year {string} is offered")]
async fn the_year_is_offered(world: &mut WebWorld, year: String) {
    let offered = options_of(world, &asked("year")).await;
    assert!(
        offered.contains(&year),
        "The years offered are {offered:?}."
    );
}

#[then(expr = "the sport {string} is offered")]
async fn the_sport_is_offered(world: &mut WebWorld, sport: String) {
    let offered = options_of(world, &asked("sport")).await;
    assert!(
        offered.contains(&sport),
        "The sports offered are {offered:?}."
    );
}

async fn limited_to(world: &WebWorld, name: &str, label: &str) {
    world
        .page()
        .locator(asked(name))
        .select_option(SelectOption::Label(label.to_owned()), None)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be chosen: {failure}"));
}

#[given(expr = "the key is limited to the year {string}")]
#[when(expr = "the key is limited to the year {string}")]
async fn the_key_is_limited_to_the_year(world: &mut WebWorld, year: String) {
    limited_to(world, "year", &year).await;
}

#[given(expr = "the key is limited to the sport {string}")]
#[when(expr = "the key is limited to the sport {string}")]
async fn the_key_is_limited_to_the_sport(world: &mut WebWorld, sport: String) {
    limited_to(world, "sport", &sport).await;
}

#[given(expr = "{string} is typed as the tournament name")]
#[when(expr = "{string} is typed as the tournament name")]
async fn is_typed_as_the_tournament_name(world: &mut WebWorld, name: String) {
    world
        .page()
        .locator(asked("tournamentName"))
        .fill(&name, None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed: {failure}"));
}

// Words the browser offers to finish the name with, as options of its list. Asked for of the site
// as they are wanted, so they are waited for, for up to three seconds, and a step that says one is
// not offered is said after one that says another is, which shows the answer has come.
async fn suggested(world: &WebWorld) -> Vec<String> {
    world
        .page()
        .locator(format!("{DIALOG} datalist option"))
        .evaluate_all("(each) => each.map((option) => option.value)", None::<()>)
        .await
        .expect("the suggestions read")
}

/// Asks for the names suggested until `wanted` is satisfied, for up to three seconds.
///
/// # Panics
///
/// Where it never is, with the names suggested last.
async fn until_suggested(world: &WebWorld, wanted: impl Fn(&[String]) -> bool) {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        let now = suggested(world).await;
        if wanted(&now) {
            return;
        }
        assert!(Instant::now() < until, "The names suggested are {now:?}.");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[then(expr = "the tournament name {string} is suggested")]
async fn the_tournament_name_is_suggested(world: &mut WebWorld, name: String) {
    until_suggested(world, |now| now.contains(&name)).await;
}

#[then(expr = "the tournament name {string} is not suggested")]
async fn the_tournament_name_is_not_suggested(world: &mut WebWorld, name: String) {
    // Waited for as a name is, since what was typed is asked of the site a moment after it is
    // typed, and the list is the answer to what was asked before until then.
    until_suggested(world, |now| !now.contains(&name)).await;
}

// What the dialog over the list says of a name there is no tournament of.
#[then("the tournament name is refused in the dialog over the list")]
async fn the_tournament_name_is_refused_in_the_dialog_over_the_list(world: &mut WebWorld) {
    let message = text_of(
        &world
            .page()
            .locator("#api-key-dialog #field-tournamentName-message"),
    )
    .await;
    assert_eq!(
        unmarked(&message).trim(),
        words_for("ApiKeyTournament.NotFound")
    );
}

#[then(expr = "the {word} key on the page is limited to {string}")]
async fn the_key_on_the_page_is_limited_to(world: &mut WebWorld, place: String, said: String) {
    assert_eq!(said_of(world, &place, ".api-key-limit").await, said);
}

#[then(expr = "the {word} key on the page is not limited to a tournament")]
async fn the_key_on_the_page_is_not_limited_to_a_tournament(world: &mut WebWorld, place: String) {
    assert_eq!(
        key_on_page(world, &place)
            .locator(".api-key-limit")
            .count()
            .await
            .expect("the limits counted"),
        0
    );
}

async fn chosen_in(world: &WebWorld, name: &str) -> String {
    unmarked(
        &text_of(
            &world
                .page()
                .locator(format!("{} option:checked", asked(name))),
        )
        .await,
    )
    .trim()
    .to_owned()
}

#[then(expr = "the year {string} is the one chosen")]
async fn the_year_is_the_one_chosen(world: &mut WebWorld, year: String) {
    assert_eq!(chosen_in(world, "year").await, year);
}

#[then(expr = "the sport {string} is the one chosen")]
async fn the_sport_is_the_one_chosen(world: &mut WebWorld, sport: String) {
    assert_eq!(chosen_in(world, "sport").await, sport);
}
