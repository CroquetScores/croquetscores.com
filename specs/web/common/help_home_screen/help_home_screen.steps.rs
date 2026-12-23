//! The steps of `help_home_screen.feature`: the English page of the help about adding the site to
//! a home screen, read as the site sends it, a section at a time.
use cucumber::{then, when};
use regex::Regex;

use crate::support::locales::help_of_every_language::ask;
use crate::support::world::WebWorld;

/// The English page, read as the section of it a reader looks at is found: by the bookmark its
/// heading carries.
struct English(String);

#[when(expr = "the English page {string} is read")]
async fn the_english_page_is_read(world: &mut WebWorld, name: String) {
    let page = ask(world, &format!("/help/{name}"), "en").await;
    world.keep(English(page));
}

fn html(world: &WebWorld) -> &str {
    world
        .kept::<English>()
        .map(|English(page)| page.as_str())
        .expect("No page was read.")
}

/// The words of some markup, as a reader reads them.
fn words_in(markup: &str) -> String {
    let unmarked = Regex::new(r"<[^>]*>")
        .expect("the pattern")
        .replace_all(markup, " ")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    Regex::new(r"\s+")
        .expect("the pattern")
        .replace_all(&unmarked, " ")
        .into_owned()
}

/// What lies under the heading with the bookmark `bookmark`, up to the next heading of its level.
fn section_of(world: &WebWorld, bookmark: &str) -> String {
    let page = html(world);
    let opening = format!(r#"<h2 id="{bookmark}">"#);
    let at = page
        .find(&opening)
        .unwrap_or_else(|| panic!("The page has no section {bookmark}."));
    let from = at + opening.len();
    let next = page[from..]
        .find("<h2")
        .map_or(page.len(), |next| from + next);
    words_in(&page[from..next])
}

#[then(expr = "the section {string} says {string}")]
async fn the_section_says(world: &mut WebWorld, bookmark: String, words: String) {
    assert!(
        section_of(world, &bookmark).contains(&words),
        "{bookmark} does not say {words}."
    );
}

#[then(expr = "the section {string} says {string} before {string}")]
async fn the_section_says_before(
    world: &mut WebWorld,
    bookmark: String,
    first: String,
    second: String,
) {
    let section = section_of(world, &bookmark);
    let at = section
        .find(&first)
        .unwrap_or_else(|| panic!("{bookmark} does not say {first}."));
    assert!(
        section[at + first.len()..].contains(&second),
        "{bookmark} does not say {second} after {first}."
    );
}

#[then(expr = "the section {string} does not say {string}")]
async fn the_section_does_not_say(world: &mut WebWorld, bookmark: String, words: String) {
    assert!(
        !section_of(world, &bookmark).contains(&words),
        "{bookmark} says {words}."
    );
}

#[then(expr = "the help page says {string}")]
async fn the_help_page_says(world: &mut WebWorld, words: String) {
    assert!(
        words_in(html(world)).contains(&words),
        "It does not say {words}."
    );
}
