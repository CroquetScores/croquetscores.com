//! A tournament's list of commentaries, in a real browser. The TypeScript steps are
//! `specs/web/public/commentaries/commentaries.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
use cucumber::{given, then};
use playwright_rs::protocol::{FilterOptions, GetByRoleOptions};
use playwright_rs::{AriaRole, Locator};

use crate::support::commentary_pages::commentary_link;
use crate::support::languages::unmarked;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::new_marks::{colour_of, danger_on};
use crate::support::world::WebWorld;

/// The words exactly, rather than anything whose words hold them, as a pattern Playwright reads
/// in a selector.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    pattern_in_selector(&format!("^{escaped}$"))
}

fn commentaries(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .commentaries > .commentary-listed")
}

fn commentary_titled(world: &WebWorld, title: &str) -> Locator {
    commentaries(world).filter(FilterOptions::default().has(world.page().locator(format!(
        ".commentary-listed-title >> internal:has-text={}",
        exactly(title)
    ))))
}

async fn text_of(found: &Locator) -> String {
    unmarked(
        &found
            .text_content()
            .await
            .expect("the text read")
            .unwrap_or_default(),
    )
    .trim()
    .to_owned()
}

#[then(expr = "{string} is among the commentaries")]
async fn is_among_the_commentaries(world: &mut WebWorld, title: String) {
    assert_eq!(
        commentary_titled(world, &title)
            .count()
            .await
            .expect("the commentaries counted"),
        1,
        "{title} is not among the commentaries once."
    );
}

#[then(regex = r#"^the (first|second|third) commentary is "(.*)"$"#)]
async fn the_nth_commentary_is(world: &mut WebWorld, which: String, title: String) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == which)
        .expect("one of the three");
    let at = i32::try_from(at).expect("a small number");
    assert_eq!(
        text_of(
            &commentaries(world)
                .nth(at)
                .locator(".commentary-listed-title")
        )
        .await,
        title
    );
}

#[then(expr = "the commentary {string} is listed as written by {string}")]
async fn the_commentary_is_listed_as_written_by(
    world: &mut WebWorld,
    title: String,
    writer: String,
) {
    assert_eq!(
        text_of(&commentary_titled(world, &title).locator(".commentary-listed-writer")).await,
        writer
    );
}

#[then("no commentaries are listed")]
async fn no_commentaries_are_listed(world: &mut WebWorld) {
    assert_eq!(
        commentaries(world)
            .count()
            .await
            .expect("the commentaries counted"),
        0,
        "Commentaries are listed."
    );
}

// The headings beneath the page's own, in the order they come.
#[then(expr = "the content's headings are {string}, {string} and {string}, in that order")]
async fn the_contents_headings_are_in_that_order(
    world: &mut WebWorld,
    first: String,
    second: String,
    third: String,
) {
    let headings: Vec<String> = world
        .page()
        .locator("main h2")
        .all_text_contents()
        .await
        .expect("the headings read")
        .iter()
        .map(|each| unmarked(each).trim().to_owned())
        .collect();
    assert_eq!(headings, vec![first, second, third]);
}

#[then(expr = "the page says {string} in bold")]
async fn the_page_says_in_bold(world: &mut WebWorld, words: String) {
    assert_eq!(
        world
            .page()
            .locator(format!(
                "main strong >> internal:has-text={}",
                exactly(&words)
            ))
            .count()
            .await
            .expect("the bold words counted"),
        1,
        "Nothing in the content says {words} in bold."
    );
}

fn link_called(world: &WebWorld, words: &str) -> Locator {
    world.page().locator("main").get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(words).exact(true)),
    )
}

#[then(expr = "{string} is drawn as a button")]
async fn is_drawn_as_a_button(world: &mut WebWorld, words: String) {
    let classes = link_called(world, &words)
        .get_attribute("class")
        .await
        .expect("the link read")
        .unwrap_or_default();
    assert!(
        classes.split_whitespace().any(|class| class == "button"),
        "It is drawn as {classes}."
    );
}

/// Whether `lower` is lower on the page, which is later in it: the page is one column.
///
/// # Panics
///
/// Where either is not drawn.
async fn below(upper: &Locator, lower: &Locator) -> bool {
    let top = upper.bounding_box().await.expect("the upper one measured");
    let bottom = lower.bounding_box().await.expect("the lower one measured");
    let (Some(top), Some(bottom)) = (top, bottom) else {
        panic!("One of them is not drawn.");
    };
    bottom.y >= top.y + top.height
}

#[then(expr = "{string} comes after the list of commentaries")]
async fn comes_after_the_list_of_commentaries(world: &mut WebWorld, words: String) {
    assert!(
        below(
            &world.page().locator("main .commentaries"),
            &link_called(world, &words)
        )
        .await,
        "{words} is not beneath the list."
    );
}

#[then(expr = "{string} comes before the heading {string}")]
async fn comes_before_the_heading(world: &mut WebWorld, words: String, heading: String) {
    assert!(
        below(
            &link_called(world, &words),
            &world.page().locator("main").get_by_role(
                AriaRole::Heading,
                Some(
                    GetByRoleOptions::default()
                        .name(heading.as_str())
                        .exact(true)
                ),
            )
        )
        .await,
        "{words} is not above {heading}."
    );
}

// What is new to the reader -------------------------------------------------------------------

// Read by opening its page, which is what reading it is, in this browser. Found by its title on
// the commentaries page of the tournament that has it.
#[given(expr = "the reader has read the commentary {string}")]
async fn the_reader_has_read_the_commentary(world: &mut WebWorld, title: String) {
    let addresses: Vec<String> = world
        .tournaments
        .values()
        .map(|tournament| tournament.address.clone())
        .collect();
    let page = world.page();
    for address in addresses {
        page.goto(&format!("{}/{address}/commentaries", world.base_url), None)
            .await
            .expect("the commentaries opened");
        let link = commentary_link(world, &title);
        if link.count().await.expect("the links counted") == 0 {
            continue;
        }
        // Waited for as the click is made, so that the page that loads is the one it leads to.
        let loaded = page
            .expect_event("load", None)
            .await
            .expect("a page to load");
        link.click(None).await.expect("the commentary pressed");
        loaded.wait().await.expect("the commentary loaded");
        return;
    }
    panic!("No tournament has the commentary {title}.");
}

#[then(regex = r#"^the commentary "(.*)" is (not )?marked as new$"#)]
async fn the_commentary_is_marked_as_new(world: &mut WebWorld, title: String, not: String) {
    let marks = commentary_titled(world, &title)
        .locator(".new-mark")
        .count()
        .await
        .expect("the marks counted");
    assert_eq!(marks, usize::from(not.is_empty()));
}

#[then(expr = "the commentary {string} is marked in red")]
async fn the_commentary_is_marked_in_red(world: &mut WebWorld, title: String) {
    let mark = commentary_titled(world, &title).locator(".new-mark");
    assert_eq!(colour_of(&mark).await, danger_on(world).await);
}

#[then(expr = "the mark on the commentary {string} is said as {string}")]
async fn the_mark_on_the_commentary_is_said_as(world: &mut WebWorld, title: String, words: String) {
    let said = commentary_titled(world, &title)
        .locator(".new-mark .visually-hidden")
        .text_content()
        .await
        .expect("the mark read");
    assert_eq!(said, Some(words));
}
