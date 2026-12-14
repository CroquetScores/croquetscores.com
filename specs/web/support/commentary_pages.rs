//! What a commentary has kept, as a reader of its pages reads it: its comments on the commentary's
//! page, and its writer, and the tournament's commentaries on their list. The commentary is found
//! by pressing its title on that list. The TypeScript harness's was
//! `specs/web/support/commentaryPages.ts`.
use cucumber::then;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use super::world::{MadeTournament, WebWorld};

/// `words` written so that a pattern matches them as they are, and nothing else.
fn escaped(words: &str) -> String {
    let mut written = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\/".contains(each) {
            written.push('\\');
        }
        written.push(each);
    }
    written
}

/// The link to a commentary on a list of them, which holds its title and its writer, so it is
/// found by the title inside it, the whole of it and nothing more.
pub fn commentary_link(world: &WebWorld, title: &str) -> Locator {
    let page = world.page();
    // Playwright reads a text written between slashes as a pattern, as `hasText` with a
    // regular expression writes it in the TypeScript harness.
    let titled = page.locator(format!(
        ".commentary-listed-title >> internal:has-text=/^{}$/",
        escaped(title)
    ));
    page.locator("main .commentary-listed a")
        .filter(FilterOptions::default().has(titled))
}

fn tournament_of<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

async fn opened(world: &WebWorld, title: &str, name: &str) {
    let page = world.page();
    page.goto(
        &format!(
            "{}/{}/commentaries",
            world.base_url,
            tournament_of(world, name).address
        ),
        None,
    )
    .await
    .expect("the commentaries opened");
    let link = commentary_link(world, title);
    assert_eq!(
        link.count().await.expect("the links counted"),
        1,
        "No commentary is called {title}."
    );
    // Waited for as the click is made, so that the page that loads is the one it leads to.
    let loaded = page
        .expect_event("load", None)
        .await
        .expect("a page to load");
    link.click(None).await.expect("the commentary pressed");
    loaded.wait().await.expect("the commentary loaded");
}

async fn texts(world: &WebWorld, title: &str, name: &str) -> Vec<String> {
    opened(world, title, name).await;
    world
        .page()
        .locator("main .comments .comment-text")
        .all_inner_texts()
        .await
        .expect("the comments read")
        .iter()
        .map(|text| text.trim().to_owned())
        .collect()
}

// Counted as a reader counts a comment's characters, which is by the letters they see and not
// the bytes.
fn characters_in(text: &str) -> usize {
    text.chars().count()
}

#[then(expr = "the commentary {string} of {string} has the comment {string}")]
async fn the_commentary_of_has_the_comment(
    world: &mut WebWorld,
    title: String,
    name: String,
    text: String,
) {
    let kept = texts(world, &title, &name).await;
    assert!(kept.contains(&text), "It has {kept:?}.");
}

#[then(expr = "the commentary {string} of {string} has a comment of {int} characters")]
async fn the_commentary_of_has_a_comment_of_characters(
    world: &mut WebWorld,
    title: String,
    name: String,
    length: usize,
) {
    let kept = texts(world, &title, &name).await;
    assert!(
        kept.iter().any(|text| characters_in(text) == length),
        "It has comments of {:?} characters.",
        kept.iter()
            .map(|text| characters_in(text))
            .collect::<Vec<_>>()
    );
}

// Kept once, and not twice, as a comment sent twice would be.
#[then(expr = "the commentary {string} of {string} has the comment {string} once")]
async fn the_commentary_of_has_the_comment_once(
    world: &mut WebWorld,
    title: String,
    name: String,
    text: String,
) {
    let kept = texts(world, &title, &name).await;
    assert_eq!(
        kept.iter().filter(|each| **each == text).count(),
        1,
        "It has {kept:?}."
    );
}

#[then(expr = "the commentary {string} of {string} does not have the comment {string}")]
async fn the_commentary_of_does_not_have_the_comment(
    world: &mut WebWorld,
    title: String,
    name: String,
    text: String,
) {
    let kept = texts(world, &title, &name).await;
    assert!(!kept.contains(&text), "It has {kept:?}.");
}

#[then(expr = "the commentary {string} of {string} has no comments")]
async fn the_commentary_of_has_no_comments(world: &mut WebWorld, title: String, name: String) {
    assert_eq!(texts(world, &title, &name).await, Vec::<String>::new());
}

#[then(expr = "the writer of the commentary {string} of {string} is the account for {string}")]
async fn the_writer_of_the_commentary_of_is_the_account_for(
    world: &mut WebWorld,
    title: String,
    name: String,
    address: String,
) {
    opened(world, &title, &name).await;
    let writer = world
        .page()
        .locator("main .commentary-writer")
        .inner_text()
        .await
        .expect("the writer read");
    let called = world
        .account_names
        .get(&address)
        .map_or("Sam Someone", String::as_str);
    assert!(writer.contains(called), "The writer is {writer}.");
}

async fn titles_of(world: &WebWorld, name: &str) -> Vec<String> {
    let page = world.page();
    page.goto(
        &format!(
            "{}/{}/commentaries",
            world.base_url,
            tournament_of(world, name).address
        ),
        None,
    )
    .await
    .expect("the commentaries opened");
    page.locator("main .commentary-listed-title")
        .all_inner_texts()
        .await
        .expect("the titles read")
        .iter()
        .map(|title| title.trim().to_owned())
        .collect()
}

#[then(expr = "the tournament {string} has the commentary {string}")]
async fn the_tournament_has_the_commentary(world: &mut WebWorld, name: String, title: String) {
    let titles = titles_of(world, &name).await;
    assert!(titles.contains(&title), "It has {titles:?}.");
}

#[then(expr = "the tournament {string} has no commentaries")]
async fn the_tournament_has_no_commentaries(world: &mut WebWorld, name: String) {
    assert_eq!(titles_of(world, &name).await, Vec::<String>::new());
}
