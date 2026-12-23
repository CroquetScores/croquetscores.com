//! The steps of `layout.feature` that check the navigation: its links, how each is drawn,
//! and which is the page being read.

use cucumber::then;

use super::{Page, attribute, every, saying};
use crate::drawn::{selector, words_of};

const NAVIGATION_LINKS: &str = "nav.menu-links a";

/// Checks that the navigation's link at `place` says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the navigation has no link at `place`, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the navigation's (first|second|third|fourth|fifth) link is "([^"]*)"$"#)]
fn the_navigations_link_is(page: &mut Page, place: String, words: String) {
    let at = ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == place)
        .expect("A place the expression allows.");
    let drawn = page.drawn();
    let links = every(&drawn, NAVIGATION_LINKS);
    let link = links
        .get(at)
        .unwrap_or_else(|| panic!("The navigation has no {place} link."));
    assert_eq!(words_of(*link), words);
}

/// Checks that the navigation offers `count` links.
///
/// # Panics
///
/// Where nothing has been drawn, or the navigation does not offer `count` links.
#[then(expr = "the navigation offers {int} links")]
fn the_navigation_offers_links(page: &mut Page, count: usize) {
    assert_eq!(every(&page.drawn(), NAVIGATION_LINKS).len(), count);
}

/// Checks that the navigation's link saying `words` leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it does not lead to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} leads to {string}")]
fn the_navigations_link_leads_to(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

/// Checks that the navigation's link saying `words` is drawn as one picture.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is not drawn as
/// one picture.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} is drawn as a picture")]
fn the_navigations_link_is_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 1);
}

/// Checks that the navigation's link saying `words` has no picture.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it has a picture.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} is not drawn as a picture")]
fn the_navigations_link_is_not_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 0);
}

// Every word the link says is in what is hidden from the eye, so nothing of it is shown.
/// Checks that the navigation's link saying `words` says them only to a screen reader.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or its words are not
/// all hidden from the eye.
#[then(expr = "the navigation's link {string} says its words only to a screen reader")]
fn the_navigations_link_says_its_words_only_to_a_screen_reader(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    let hidden: Vec<String> = link
        .select(&selector(".visually-hidden"))
        .map(words_of)
        .collect();
    assert_eq!(hidden, vec![words]);
}

/// Checks that the navigation marks its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is not marked as
/// the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation marks {string} as the page being read")]
fn the_navigation_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the navigation does not mark its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is marked as the
/// page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation does not mark {string} as the page being read")]
fn the_navigation_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), None);
}
