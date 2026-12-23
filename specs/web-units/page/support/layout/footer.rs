//! The steps of `layout.feature` that check the footer: what it says, its button, the
//! version, its links, the name in the copyright, and the choice of theme and of language.

use cucumber::then;
use url::Url;

use super::{Page, attribute, every, none, saying, says, the};
use crate::drawn::words_of;

const FOOTER: &str = "footer.site-footer";
const FOOTER_LINKS: &str = "footer.site-footer .site-footer-links a";

/// Checks that a paragraph of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or no paragraph of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer says {string}")]
fn the_footer_says(page: &mut Page, words: String) {
    assert!(
        says(&page.drawn(), &format!("{FOOTER} p"), &words),
        "The footer does not say {words}."
    );
}

/// Checks that a button of the footer says `words`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no button of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer has a button {string}")]
fn the_footer_has_a_button(page: &mut Page, words: String) {
    saying(&page.drawn(), &format!("{FOOTER} button"), &words);
}

/// Checks that no button of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a button of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer has no button {string}")]
fn the_footer_has_no_button(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), &format!("{FOOTER} button"), &words));
}

/// Checks that the footer's button saying `words` is hidden.
///
/// # Panics
///
/// Where nothing has been drawn, or no button of the footer says `words`, or it is not hidden.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the button {string} is hidden")]
fn the_button_is_hidden(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let button = saying(&drawn, &format!("{FOOTER} button"), &words);
    assert!(attribute(button, "hidden").is_some());
}

/// Checks that the footer carries the site's version as `version`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one version in the footer, or it is
/// not `version`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer carries the version {string}")]
fn the_footer_carries_the_version(page: &mut Page, version: String) {
    assert_eq!(
        words_of(the(&page.drawn(), &format!("{FOOTER} .site-version"))),
        version
    );
}

/// Checks that the page carries no version.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a version.
#[then("the footer carries no version")]
fn the_footer_carries_no_version(page: &mut Page) {
    none(&page.drawn(), ".site-version");
}

/// Checks that the footer's link saying `words` leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link of the footer says `words`, or it does not lead to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers {string} leading to {string}")]
fn the_footer_offers(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

/// Checks that no link of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a link of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer does not offer {string}")]
fn the_footer_does_not_offer(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), FOOTER_LINKS, &words));
}

/// Where the footer's link saying `words` leads, as an address.
///
/// # Panics
///
/// Where nothing has been drawn, or no link of the footer says `words`, or it leads nowhere or to
/// something that is not an address.
fn written_to(page: &Page, words: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, words);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

/// Checks that the footer's link saying `words` writes an email to `address`.
///
/// # Panics
///
/// As `written_to` does: where nothing has been drawn, or no link of the footer says `words`, or it
/// leads nowhere or to something that is not an address; or where it does not write an email to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the link {string} writes to {string}")]
fn the_link_writes_to(page: &mut Page, words: String, address: String) {
    let written = written_to(page, &words);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

/// Checks that the email the footer's link saying `words` writes has the one subject `subject`.
///
/// # Panics
///
/// As `written_to` does: where nothing has been drawn, or no link of the footer says `words`, or it
/// leads nowhere or to something that is not an address; or where the email it writes has not the
/// one subject `subject`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subject of the link {string} is {string}")]
fn the_subject_of_the_link_is(page: &mut Page, words: String, subject: String) {
    let written = written_to(page, &words);
    let subjects: Vec<String> = written
        .query_pairs()
        .filter(|(name, _)| name == "subject")
        .map(|(_, value)| value.into_owned())
        .collect();
    assert_eq!(subjects, vec![subject]);
}

/// The name in the copyright line, as the address it writes to, found by the name it shows.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the copyright line says `name`, or it leads nowhere
/// or to something that is not an address.
fn name_writes_to(page: &Page, name: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), name);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

/// Checks that the name `name` in the copyright line writes an email to `address`.
///
/// # Panics
///
/// As `name_writes_to` does: where nothing has been drawn, or no link in the copyright line says
/// `name`, or it leads nowhere or to something that is not an address; or where it does not write
/// an email to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright writes to {string}")]
fn the_name_in_the_copyright_writes_to(page: &mut Page, name: String, address: String) {
    let written = name_writes_to(page, &name);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

/// Checks that the email the name `name` in the copyright line writes has the one subject
/// `subject`.
///
/// # Panics
///
/// As `name_writes_to` does: where nothing has been drawn, or no link in the copyright line says
/// `name`, or it leads nowhere or to something that is not an address; or where the email it writes
/// has not the one subject `subject`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright has the subject {string}")]
fn the_name_in_the_copyright_has_the_subject(page: &mut Page, name: String, subject: String) {
    let written = name_writes_to(page, &name);
    let subjects: Vec<String> = written
        .query_pairs()
        .filter(|(name, _)| name == "subject")
        .map(|(_, value)| value.into_owned())
        .collect();
    assert_eq!(subjects, vec![subject]);
}

/// Checks that a screen reader announces the name `name` in the copyright line as `announced`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the copyright line says `name`, or it is not
/// announced as `announced`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright is announced as {string}")]
fn the_name_in_the_copyright_is_announced_as(page: &mut Page, name: String, announced: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), &name);
    assert_eq!(attribute(link, "aria-label"), Some(announced.as_str()));
}

const THEMES: &str = "footer.site-footer form.theme button";

/// Checks that the footer offers the theme `words`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no theme in the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers the theme {string}")]
fn the_footer_offers_the_theme(page: &mut Page, words: String) {
    saying(&page.drawn(), THEMES, &words);
}

/// Checks that the footer marks the theme `words` as the one chosen.
///
/// # Panics
///
/// Where nothing has been drawn, or no theme in the footer says `words`, or it is not marked as
/// chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the theme {string} is marked as chosen")]
fn the_theme_is_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        Some("true")
    );
}

/// Checks that the footer does not mark the theme `words` as the one chosen.
///
/// # Panics
///
/// Where nothing has been drawn, or no theme in the footer says `words`, or it is marked as chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the theme {string} is not marked as chosen")]
fn the_theme_is_not_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        None
    );
}

/// Where choosing in the footer's `form` sends the reader back to.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's `form` has not exactly one field saying where to
/// return to.
fn returns_to(page: &Page, form: &str) -> String {
    let drawn = page.drawn();
    let field = the(&drawn, &format!("{FOOTER} {form} input[name=\"return\"]"));
    attribute(field, "value").unwrap_or_default().to_owned()
}

/// Checks that choosing a theme sends the reader back to `path`.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's choice of theme has not exactly one field saying
/// where to return to, or it does not say `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "choosing a theme returns the reader to {string}")]
fn choosing_a_theme_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.theme"), path);
}

const LANGUAGES: &str = "footer.site-footer form.language select option";

/// Checks that the footer offers the language named `name`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no language in the footer is named `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers the language {string}")]
fn the_footer_offers_the_language(page: &mut Page, name: String) {
    saying(&page.drawn(), LANGUAGES, &name);
}

/// Checks that the language named `name` is said to be named in the language tagged `tag`.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be named in `tag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named in {string}")]
fn the_language_is_named_in(page: &mut Page, name: String, tag: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "lang"),
        Some(tag.as_str())
    );
}

/// Checks that the language named `name` is said to be written left to right.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be written left to right.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named left to right")]
fn the_language_is_named_left_to_right(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("ltr")
    );
}

/// Checks that the language named `name` is said to be written right to left.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be written right to left.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named right to left")]
fn the_language_is_named_right_to_left(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("rtl")
    );
}

/// Checks that the language named `name` is the one language chosen in the footer.
///
/// # Panics
///
/// Where nothing has been drawn, or the language named `name` is not the one language chosen.
#[then(expr = "the language chosen is {string}")]
fn the_language_chosen_is(page: &mut Page, name: String) {
    let drawn = page.drawn();
    let chosen: Vec<String> = every(&drawn, LANGUAGES)
        .into_iter()
        .filter(|option| attribute(*option, "selected").is_some())
        .map(words_of)
        .collect();
    assert_eq!(chosen, vec![name]);
}

/// Checks that choosing a language sends the reader back to `path`.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's choice of language has not exactly one field
/// saying where to return to, or it does not say `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "choosing a language returns the reader to {string}")]
fn choosing_a_language_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.language"), path);
}

/// Checks that the page offers no choice of language.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a choice of language.
#[then("the footer offers no choice of language")]
fn the_footer_offers_no_choice_of_language(page: &mut Page) {
    none(&page.drawn(), "form.language");
}
