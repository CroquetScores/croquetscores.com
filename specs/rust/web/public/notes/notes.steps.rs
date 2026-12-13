//! The Notes page of a tournament, and the marks the section bar draws for what is new. The
//! TypeScript is `specs/web/public/notes/notes.steps.ts`.
//!
//! The Notes page is drawn by the server, with no scripting, so what is read is there once the
//! page has loaded.
use cucumber::{given, then};
use playwright_rs::protocol::{FilterOptions, GetByRoleOptions};
use playwright_rs::{AriaRole, Locator};

use crate::public_search_search::navigated_by;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::new_marks::{colour_of, danger_on};
use crate::support::world::WebWorld;

fn notes(world: &WebWorld) -> Locator {
    world.page().locator("main .note-listed")
}

/// What Playwright reads as the whole of an element's words being `words` and nothing more, put
/// in a selector, since playwright-rs's `hasText` takes text and not a pattern. A title is the
/// user's own words, so any character in it that a pattern would read as more than itself is
/// escaped.
pub fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{escaped}$"))
    )
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

fn note_listed(world: &WebWorld, title: &str) -> Locator {
    notes(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!(".note-listed-title >> {}", exactly(title))),
        ),
    )
}

async fn title_of(note: &Locator) -> String {
    note.locator(".note-listed-title")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The note's title could not be read: {failure}"))
        .trim()
        .to_owned()
}

// Read by opening its page, which is what reading it is, in this browser. Found by its title on
// the notes page of the tournament that has it.
#[given(expr = "the reader has read the note {string}")]
async fn the_reader_has_read_the_note(world: &mut WebWorld, title: String) {
    let addresses: Vec<String> = world
        .tournaments
        .values()
        .map(|made| made.address.clone())
        .collect();
    for address in addresses {
        let page = world.page();
        page.goto(&format!("{}/{address}/notes", world.base_url), None)
            .await
            .unwrap_or_else(|failure| panic!("The notes of {address} would not open: {failure}"));
        let link = page.get_by_role(
            AriaRole::Link,
            Some(GetByRoleOptions::default().name(title.clone()).exact(true)),
        );
        if count_of(&link).await == 0 {
            continue;
        }
        navigated_by(world, || async {
            link.click(None).await.unwrap_or_else(|failure| {
                panic!("The note {title} could not be pressed: {failure}")
            });
        })
        .await;
        return;
    }
    panic!("No tournament has the note {title}.");
}

// What another browser is to these scenarios is a browser with none of this one's cookies, so
// this one's are cleared rather than a second one opened.
#[given("the reader opens another browser")]
async fn the_reader_opens_another_browser(world: &mut WebWorld) {
    world
        .context()
        .clear_cookies(None)
        .await
        .unwrap_or_else(|failure| panic!("The cookies could not be cleared: {failure}"));
}

#[then(expr = "{string} is among the notes")]
async fn is_among_the_notes(world: &mut WebWorld, title: String) {
    assert_eq!(count_of(&note_listed(world, &title)).await, 1);
}

#[then(regex = r#"^the (first|second) note is "(.*)"$"#)]
async fn the_note_is(world: &mut WebWorld, which: String, title: String) {
    let note = notes(world).nth(i32::from(which != "first"));
    assert_eq!(title_of(&note).await, title);
}

#[then(expr = "the note {string} was written {string} ago")]
async fn the_note_was_written_ago(world: &mut WebWorld, title: String, ago: String) {
    let said = note_listed(world, &title)
        .locator(".note-listed-ago")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("When {title} was written could not be read: {failure}"));
    assert_eq!(said.trim(), ago);
}

#[then(regex = r#"^the note "(.*)" is (not )?marked as new$"#)]
async fn the_note_is_marked_as_new(world: &mut WebWorld, title: String, not: String) {
    let marks = count_of(&note_listed(world, &title).locator(".new-mark")).await;
    assert_eq!(marks, usize::from(not.is_empty()));
}

#[then(expr = "the note {string} is marked in red")]
async fn the_note_is_marked_in_red(world: &mut WebWorld, title: String) {
    let mark = note_listed(world, &title).locator(".new-mark");
    assert_eq!(colour_of(&mark).await, danger_on(world).await);
}

#[then(expr = "the mark on the note {string} is said as {string}")]
async fn the_mark_on_the_note_is_said_as(world: &mut WebWorld, title: String, words: String) {
    let said = note_listed(world, &title)
        .locator(".new-mark .visually-hidden")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The mark could not be read: {failure}"));
    assert_eq!(said.as_deref(), Some(words.as_str()));
}

// The section bar's --------------------------------------------------------------------------

fn section_item(world: &WebWorld, label: &str) -> Locator {
    world.page().locator(".site-sections li").filter(
        FilterOptions::default().has(world.page().locator(format!(r#"a:text-is("{label}")"#))),
    )
}

#[then(regex = r#"^the section "(.*)" is (not )?marked as new$"#)]
async fn the_section_is_marked_as_new(world: &mut WebWorld, label: String, not: String) {
    let marks = count_of(&section_item(world, &label).locator(".new-mark")).await;
    assert_eq!(marks, usize::from(not.is_empty()));
}

#[then(expr = "the section {string} is marked in red")]
async fn the_section_is_marked_in_red(world: &mut WebWorld, label: String) {
    let mark = section_item(world, &label).locator(".new-mark");
    assert_eq!(colour_of(&mark).await, danger_on(world).await);
}

#[then(expr = "the mark on the section {string} is said as {string}")]
async fn the_mark_on_the_section_is_said_as(world: &mut WebWorld, label: String, words: String) {
    let said = section_item(world, &label)
        .locator(".new-mark .visually-hidden")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The mark could not be read: {failure}"));
    assert_eq!(said.as_deref(), Some(words.as_str()));
}
