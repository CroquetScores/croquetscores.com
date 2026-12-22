//! The steps of `layout.feature` that check the header: the site's name, the way past it,
//! the tournament and the page it names, its title and subtitle, and its search; and the banner of
//! a try website, which comes before it.

use cucumber::then;

use super::{Page, attribute, none, place, says, the};
use crate::drawn::words_of;

/// Checks that the site's name in the header is `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one site's name in the header, or it
/// is not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's name in the header is {string}")]
fn the_sites_name_in_the_header_is(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), "header.site-bar a.site-name")),
        name
    );
}

/// Checks that the site's name in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one site's name in the header, or it
/// does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's name in the header leads to {string}")]
fn the_sites_name_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let name = the(&drawn, "header.site-bar a.site-name");
    assert_eq!(attribute(name, "href"), Some(address.as_str()));
}

/// Checks that the link past the header says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one link past the header, or it does
/// not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's way past it says {string}")]
fn the_headers_way_past_it_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "a.skip-link")), words);
}

/// Checks that the link past the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one link past the header, or it does
/// not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's way past it leads to {string}")]
fn the_headers_way_past_it_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "a.skip-link"), "href"),
        Some(address.as_str())
    );
}

/// Checks that the header names the tournament `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one tournament named in the header, or
/// it is not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header names the tournament {string}")]
fn the_header_names_the_tournament(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-names-bar .site-tournament")),
        name
    );
}

/// Checks that the tournament named in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one tournament named in the header, or
/// it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament named in the header leads to {string}")]
fn the_tournament_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let tournament = the(&drawn, ".site-names-bar .site-tournament");
    assert_eq!(attribute(tournament, "href"), Some(address.as_str()));
}

/// Checks that the header names no tournament.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a tournament named in the header.
#[then("the header names no tournament")]
fn the_header_names_no_tournament(page: &mut Page) {
    none(&page.drawn(), ".site-tournament");
}

/// Checks that the header names the page `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one page named in the header, or it is
/// not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header names the page {string}")]
fn the_header_names_the_page(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-names-bar .site-page")),
        name
    );
}

/// Checks that the page named in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one page named in the header, or it
/// does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page named in the header leads to {string}")]
fn the_page_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let named = the(&drawn, ".site-names-bar .site-page");
    assert_eq!(attribute(named, "href"), Some(address.as_str()));
}

/// Checks that the title beneath the header is `title`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one title beneath the header, or it is
/// not `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's title is {string}")]
fn the_headers_title_is(page: &mut Page, title: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-title-bar h1.page-title")),
        title
    );
}

/// Checks that the header has no title beneath it.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a title beneath the header.
#[then("the header has no title")]
fn the_header_has_no_title(page: &mut Page) {
    none(&page.drawn(), ".site-title-bar");
}

/// Checks that the tournament's subtitle says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one subtitle, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subtitle says {string}")]
fn the_subtitle_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), ".tournament-subtitle")), words);
}

/// Checks that the tournament's subtitle has `words` in bold.
///
/// # Panics
///
/// Where nothing has been drawn, or nothing in bold in the subtitle says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subtitle has {string} in bold")]
fn the_subtitle_has_in_bold(page: &mut Page, words: String) {
    assert!(says(&page.drawn(), ".tournament-subtitle strong", &words));
}

/// Checks that the tournament's subtitle carries no script.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a script in the subtitle.
#[then("the subtitle has no script")]
fn the_subtitle_has_no_script(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle script");
}

/// Checks that the page has no subtitle.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a subtitle.
#[then("the page has no subtitle")]
fn the_page_has_no_subtitle(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle");
}

/// Checks that the header has the search.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one search in the header.
#[then("the header has the search")]
fn the_header_has_the_search(page: &mut Page) {
    the(&page.drawn(), "header.site-bar form.site-search");
}

/// Checks that the page has no search.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a search.
#[then("the header has no search")]
fn the_header_has_no_search(page: &mut Page) {
    none(&page.drawn(), "form.site-search");
}

/// Checks that the search holds nothing.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one field in the search, or it holds
/// something.
#[then("the search is empty")]
fn the_search_is_empty(page: &mut Page) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(""));
}

/// Checks that the search holds `searched`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one field in the search, or it does
/// not hold `searched`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the search holds {string}")]
fn the_search_holds(page: &mut Page, searched: String) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(searched.as_str()));
}

/// Checks that the banner of a try website says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one banner, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page says {string} in its banner")]
fn the_page_says_in_its_banner(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), ".try-banner")), words);
}

/// Checks that the banner of a try website comes before the header.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one banner and one header, or the
/// header comes first.
#[then("the banner comes before the site bar")]
fn the_banner_comes_before_the_site_bar(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, ".try-banner") < place(&drawn, "header.site-bar"));
}

/// Checks that the page has no banner.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a banner.
#[then("the page has no banner")]
fn the_page_has_no_banner(page: &mut Page) {
    none(&page.drawn(), ".try-banner");
}
