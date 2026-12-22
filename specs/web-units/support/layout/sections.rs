//! The steps of `layout.feature` that check the sections a page moves between: the bar,
//! its tiles, which is being read and which is new, and the mark of something new.

use cucumber::then;
use scraper::{ElementRef, Html};

use super::{Page, attribute, every, none, place, the};
use crate::drawn::{selector, words_of};

const SECTION_LINKS: &str = "nav.site-sections a";

/// The item of the section bar that holds the link saying `label`.
///
/// # Panics
///
/// Where no link in the section bar says `label`.
fn section_item<'a>(drawn: &'a Html, label: &str) -> ElementRef<'a> {
    every(drawn, "nav.site-sections li")
        .into_iter()
        .find(|item| {
            item.select(&selector("a"))
                .any(|link| words_of(link) == label)
        })
        .unwrap_or_else(|| panic!("The section bar has no section {label}."))
}

/// The link of the section bar that leads to `address`.
///
/// # Panics
///
/// Where no link in the section bar leads to `address`.
fn section_leading_to<'a>(drawn: &'a Html, address: &str) -> ElementRef<'a> {
    every(drawn, SECTION_LINKS)
        .into_iter()
        .find(|link| attribute(*link, "href") == Some(address))
        .unwrap_or_else(|| panic!("No section leads to {address}."))
}

/// Checks that the section bar's link to `address` says `label`.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it does
/// not say `label`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar offers {string} leading to {string}")]
fn the_section_bar_offers(page: &mut Page, label: String, address: String) {
    let drawn = page.drawn();
    assert_eq!(words_of(section_leading_to(&drawn, &address)), label);
}

/// Checks that the section bar marks its link to `address` as the section being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it is not
/// marked as being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar marks the section leading to {string} as being read")]
fn the_section_bar_marks_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the section bar does not mark its link to `address` as the section being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it is
/// marked as being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar does not mark the section leading to {string} as being read")]
fn the_section_bar_does_not_mark_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), None);
}

/// Checks that the section labelled `label` is drawn as a competition's tile.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it is not drawn
/// as a tile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is drawn as a tile")]
fn the_section_is_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

/// Checks that the section labelled `label` is not drawn as a competition's tile.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it is drawn as a
/// tile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is not drawn as a tile")]
fn the_section_is_not_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(!item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

/// Checks that the section labelled `label` carries one mark of something new.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it does not
/// carry exactly one mark of something new.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is marked as new")]
fn the_section_is_marked_as_new(page: &mut Page, label: String) {
    let drawn = page.drawn();
    assert_eq!(
        section_item(&drawn, &label)
            .select(&selector(".new-mark"))
            .count(),
        1
    );
}

/// Checks that the section labelled `label` carries no mark of something new.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it carries a
/// mark of something new.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is not marked as new")]
fn the_section_is_not_marked_as_new(page: &mut Page, label: String) {
    let drawn = page.drawn();
    assert_eq!(
        section_item(&drawn, &label)
            .select(&selector(".new-mark"))
            .count(),
        0
    );
}

// The link's own words, which the mark beside it is not among.
/// Checks that the link of the section labelled `label` says `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or its link does
/// not say `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is named {string}")]
fn the_section_is_named(page: &mut Page, label: String, name: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    let link = item
        .select(&selector("a"))
        .next()
        .expect("A section is a link.");
    assert_eq!(words_of(link), name);
}

/// Checks that the page has no section bar.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a section bar.
#[then("the page has no section bar")]
fn the_page_has_no_section_bar(page: &mut Page) {
    none(&page.drawn(), "nav.site-sections");
}

/// Checks that the page's own navigation comes after the header.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one header and one navigation of its
/// own, or its navigation comes first.
#[then("the page has its own navigation beneath the header")]
fn the_page_has_its_own_navigation_beneath_the_header(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, "nav.own-navigation") > place(&drawn, "header.site-bar"));
}

/// Checks that the mark of something new says `words` to a screen reader.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one mark with words for a screen
/// reader, or they are not `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the mark says {string} to a screen reader")]
fn the_mark_says_to_a_screen_reader(page: &mut Page, words: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".new-mark .visually-hidden")),
        words
    );
}

/// Checks that the mark of something new is a picture a screen reader passes over.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one picture in the mark, or it is not
/// hidden from a screen reader.
#[then("the mark is drawn as a picture hidden from a screen reader")]
fn the_mark_is_drawn_as_a_picture_hidden_from_a_screen_reader(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, ".new-mark svg"), "aria-hidden"),
        Some("true")
    );
}
