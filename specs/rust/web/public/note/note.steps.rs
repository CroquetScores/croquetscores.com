//! A manager note's own page, in a real browser. The TypeScript is
//! `specs/web/public/note/note.steps.ts`.
//!
//! A note's page is drawn by the server, so what is read is there once the page has loaded.
use cucumber::{given, then};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, Locator};

use crate::support::world::WebWorld;

fn note_text(world: &WebWorld) -> Locator {
    world.page().locator("main .note-text")
}

fn link_in_note(world: &WebWorld, words: &str) -> Locator {
    note_text(world).get_by_role(
        AriaRole::Link,
        Some(
            GetByRoleOptions::default()
                .name(words.to_owned())
                .exact(true),
        ),
    )
}

async fn inner_text_of(found: &Locator) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The note could not be read: {failure}"))
}

#[then(expr = "the note draws {string} bold")]
async fn the_note_draws_bold(world: &mut WebWorld, words: String) {
    let bold = note_text(world)
        .locator("strong")
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The note could not be read: {failure}"));
    assert_eq!(bold, [words]);
}

#[then(expr = "the note's link {string} leads to {string}")]
async fn the_notes_link_leads_to(world: &mut WebWorld, words: String, href: String) {
    let found = link_in_note(world, &words)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link {words} could not be read: {failure}"));
    assert_eq!(found.as_deref(), Some(href.as_str()));
}

#[then(expr = "the note's link {string} is marked as not vouched for")]
async fn the_notes_link_is_marked_as_not_vouched_for(world: &mut WebWorld, words: String) {
    let rel = link_in_note(world, &words)
        .get_attribute("rel")
        .await
        .unwrap_or_else(|failure| panic!("The link {words} could not be read: {failure}"))
        .unwrap_or_default();
    let marks: Vec<&str> = rel.split_whitespace().collect();
    assert!(marks.contains(&"nofollow"), "It is marked {rel}.");
    assert!(marks.contains(&"ugc"), "It is marked {rel}.");
}

#[then(expr = "the note says {string}")]
async fn the_note_says(world: &mut WebWorld, said: String) {
    assert_eq!(inner_text_of(&note_text(world)).await.trim(), said);
}

// What the note's script would have done, had it run: the page's title set to "ran".
#[then("nothing the note says has run")]
async fn nothing_the_note_says_has_run(world: &mut WebWorld) {
    let title = world
        .page()
        .title()
        .await
        .unwrap_or_else(|failure| panic!("The page's title could not be read: {failure}"));
    assert_ne!(title, "ran");
}

#[then(expr = "the note was written {string} ago")]
async fn the_note_was_written_ago(world: &mut WebWorld, ago: String) {
    let said = inner_text_of(&world.page().locator("main .note-ago")).await;
    assert_eq!(said.trim(), ago);
}

#[then(expr = "the note was edited {string} ago")]
async fn the_note_was_edited_ago(world: &mut WebWorld, ago: String) {
    let said = inner_text_of(&world.page().locator("main .note-edited-ago")).await;
    assert_eq!(said.trim(), ago);
}

#[then("the note does not say it was edited")]
async fn the_note_does_not_say_it_was_edited(world: &mut WebWorld) {
    let count = world
        .page()
        .locator("main .note-edited")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0);
}

/// The paragraphs the scenario has said the next manager note has, as typed.
#[derive(Default)]
struct Paragraphs(Vec<String>);

// Paragraphs are kept as typed, parted by a blank line, as Markdown has them.
#[given(expr = "the manager note has a paragraph {string}")]
async fn the_manager_note_has_a_paragraph(world: &mut WebWorld, paragraph: String) {
    let Paragraphs(paragraphs) = world.kept_mut::<Paragraphs>();
    paragraphs.push(paragraph);
    let says = paragraphs.join("\n\n");
    world.note_says = says;
}

// A full line of space is one line of the text: the leading the page reads in multiplied by the
// font size, as the browser works it out.
#[then("the second paragraph of the note starts a full line below the first")]
async fn the_second_paragraph_of_the_note_starts_a_full_line_below_the_first(world: &mut WebWorld) {
    let paragraphs = note_text(world).locator("p");
    let count = paragraphs
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The note could not be read: {failure}"));
    assert_eq!(count, 2);
    let first = paragraphs
        .nth(0)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The first paragraph could not be measured: {failure}"));
    let second = paragraphs
        .nth(1)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The second paragraph could not be measured: {failure}"));
    let line = paragraphs
        .nth(0)
        .evaluate::<f64, ()>(
            "(found) => parseFloat(getComputedStyle(found).lineHeight)",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The note's line could not be read: {failure}"));
    let (Some(first), Some(second)) = (first, second) else {
        panic!("A paragraph is not shown.");
    };
    let between = second.y - (first.y + first.height);
    assert!(
        (between - line).abs() < 1.0,
        "The space between is {between}px, not a line of {line}px."
    );
}
