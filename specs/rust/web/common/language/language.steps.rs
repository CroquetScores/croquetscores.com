//! The steps of `language.feature`: the language a page is in, chosen by the reader or asked for
//! by their browser, as the browser shows it.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::SelectOption;

use crate::support::headers::telling;
use crate::support::languages::unmarked;
use crate::support::marks::{announced_as, is_marked, unmarked_within};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

// A browser that says nothing of what its reader reads. The browser's own is replaced by an empty
// one, rather than left to say what the machine does.
#[given("a browser that asks for no language")]
async fn a_browser_that_asks_for_no_language(world: &mut WebWorld) {
    telling(world, "accept-language", "").await;
}

const LIST: &str = "form.language select";

/// The option of the list for the language `tag`, found by its value written as a string of the
/// selector's own, so that what a scenario names is never read as part of the selector.
fn option_for(world: &WebWorld, tag: &str) -> Locator {
    let value = serde_json::to_string(tag).expect("the tag written as a string");
    world
        .page()
        .locator(format!("{LIST} option[value={value}]"))
}

// Picked from the list, and made with the button beside it, as a reader does.
#[given(expr = "the language {string} is chosen")]
#[when(expr = "the language {string} is chosen")]
async fn the_language_is_chosen(world: &mut WebWorld, tag: String) {
    let page = world.page();
    page.locator(LIST)
        .select_option(SelectOption::Value(tag.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{tag} could not be picked: {failure}"));
    // The first, as Playwright's page.click takes it, which is not held to finding only one.
    page.locator("form.language button[type=submit]")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The language could not be changed: {failure}"));
    page.wait_for_load_state(None)
        .await
        .expect("the page in the language loaded");
}

#[then(expr = "the language {string} is offered as {string}")]
async fn the_language_is_offered_as(world: &mut WebWorld, tag: String, name: String) {
    let offered = option_for(world, &tag);
    assert_eq!(
        offered.count().await.expect("the list read"),
        1,
        "{tag} is not offered."
    );
    let shown = offered.text_content().await.expect("the option read");
    assert_eq!(shown.as_deref().map(str::trim), Some(name.as_str()));
    assert_eq!(
        offered
            .get_attribute("lang")
            .await
            .expect("the option read"),
        Some(tag.clone()),
        "{tag} is not said to be in {tag}."
    );
}

// What the list shows before anyone touches it.
#[then(expr = "the language {string} is the one in force")]
async fn the_language_is_the_one_in_force(world: &mut WebWorld, tag: String) {
    let chosen = world
        .page()
        .locator(LIST)
        .input_value(None)
        .await
        .expect("the list read");
    assert_eq!(chosen, tag);
}

async fn opened(world: &WebWorld, path: &str) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

// The pages a reader is brought to without having asked for them, by the address the site gives
// them.
#[when("the page shown after registering is opened")]
async fn the_page_shown_after_registering_is_opened(world: &mut WebWorld) {
    opened(world, "/account/welcome").await;
}

#[when("the page asking for scripting is opened")]
async fn the_page_asking_for_scripting_is_opened(world: &mut WebWorld) {
    opened(world, "/account/java-script-required").await;
}

#[when("the page saying registering is suspended is opened")]
async fn the_page_saying_registering_is_suspended_is_opened(world: &mut WebWorld) {
    opened(world, "/account/registrations-suspended").await;
}

// Which of the pages the reader is on, by the words it is headed with. Read with the test
// locale's marks taken off, so that the step says the same thing whatever language the page is
// in: what it is here to tell apart is the pages, and whether the words came from a catalogue is
// the step beside it.
#[then(expr = "the page says the words for {string}")]
async fn the_page_says_the_words_for(world: &mut WebWorld, key: String) {
    let shown = unmarked(
        &world
            .page()
            .locator("main")
            .inner_text()
            .await
            .expect("the page read"),
    );
    assert!(shown.contains(words_for(&key)), "The page says {shown:?}.");
}

#[then("the way to skip to the content is in the test locale")]
async fn the_way_to_skip_to_the_content_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, ".skip-link", &[]).await;
    assert_eq!(
        stray,
        Vec::<String>::new(),
        "The way to the content came from elsewhere."
    );
}

#[then("the navigation is named in the test locale")]
async fn the_navigation_is_named_in_the_test_locale(world: &mut WebWorld) {
    let named = announced_as(world, "nav.menu-links")
        .await
        .expect("The navigation is not named.");
    assert!(is_marked(&named), "The navigation is named {named:?}.");
}

// The link most pages carry back to the home page, which names the site as the plea does, and
// takes the name the same way.
#[then(regex = r#"^the way back to the home page names the site "([^"]*)"$"#)]
async fn the_way_back_to_the_home_page_names_the_site(world: &mut WebWorld, site_name: String) {
    let back = unmarked(
        &world
            .page()
            .locator(r#"main a[href="/"]"#)
            .first()
            .inner_text()
            .await
            .expect("the way back read"),
    );
    assert!(back.contains(&site_name), "The way back says {back:?}.");
}

// What the page says about the way it is read, which a browser lays the whole page out by.
async fn direction(world: &WebWorld) -> String {
    world
        .page()
        .evaluate::<(), String>("document.documentElement.dir", None)
        .await
        .expect("the page asked which way it reads")
}

#[then("the page reads from right to left")]
async fn the_page_reads_from_right_to_left(world: &mut WebWorld) {
    assert_eq!(direction(world).await, "rtl");
}

#[then("the page reads from left to right")]
async fn the_page_reads_from_left_to_right(world: &mut WebWorld) {
    assert_ne!(direction(world).await, "rtl");
}

// Said on each language in the list, so that its name reads the way its own language does
// whichever way the page around it is read.
async fn offered_reading(world: &WebWorld, tag: &str) -> Option<String> {
    let offered = option_for(world, tag);
    assert_eq!(
        offered.count().await.expect("the list read"),
        1,
        "{tag} is not offered."
    );
    offered.get_attribute("dir").await.expect("the option read")
}

#[then(expr = "the language {string} is offered reading from right to left")]
async fn the_language_is_offered_reading_from_right_to_left(world: &mut WebWorld, tag: String) {
    assert_eq!(offered_reading(world, &tag).await.as_deref(), Some("rtl"));
}

#[then(expr = "the language {string} is offered reading from left to right")]
async fn the_language_is_offered_reading_from_left_to_right(world: &mut WebWorld, tag: String) {
    assert_eq!(offered_reading(world, &tag).await.as_deref(), Some("ltr"));
}
