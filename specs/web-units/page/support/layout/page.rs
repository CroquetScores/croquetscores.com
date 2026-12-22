//! The steps of `layout.feature` that check the page as a whole: its title, description,
//! language, direction, theme, stylesheets, scripts, panel and content.

use croquetscores_web::page::text_size_script::TEXT_SIZE_SCRIPT;
use cucumber::then;
use scraper::{ElementRef, Html};

use super::{ASSETS, Page, attribute, every, none, says, the};
use crate::drawn::words_of;

/// Checks that the page's title is `title`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one title in its head, or it is not
/// `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's title is {string}")]
fn the_pages_title_is(page: &mut Page, title: String) {
    assert_eq!(
        the(&page.drawn(), "head title").text().collect::<String>(),
        title
    );
}

/// Checks that the page's description is `description`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one description in its head, or it is
/// not `description`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page describes itself as {string}")]
fn the_page_describes_itself_as(page: &mut Page, description: String) {
    let drawn = page.drawn();
    let meta = the(&drawn, r#"head meta[name="description"]"#);
    assert_eq!(attribute(meta, "content"), Some(description.as_str()));
}

/// Checks that the page has no description.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a description.
#[then("the page has no description")]
fn the_page_has_no_description(page: &mut Page) {
    none(&page.drawn(), r#"meta[name="description"]"#);
}

/// Checks that the page says it is in the language tagged `tag`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not say it is
/// in `tag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's language is {string}")]
fn the_pages_language_is(page: &mut Page, tag: String) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "lang"), Some(tag.as_str()));
}

/// Checks that the page says it is written right to left.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not say it is
/// written right to left.
#[then("the page is written right to left")]
fn the_page_is_written_right_to_left(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), Some("rtl"));
}

/// Checks that the page leaves its direction to the language it is in.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it says what
/// direction it is written in.
#[then("the page says nothing of its direction")]
fn the_page_says_nothing_of_its_direction(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), None);
}

/// Checks that the page names the theme `theme`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not name
/// `theme`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's theme is {string}")]
fn the_pages_theme_is(page: &mut Page, theme: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "html"), "data-theme"),
        Some(theme.as_str())
    );
}

/// Checks that the page names no theme, leaving it to the reader's system.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it names a theme.
#[then("the page names no theme")]
fn the_page_names_no_theme(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "data-theme"), None);
}

/// Checks that the page names the site's stylesheet by the address the site gives it.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one stylesheet in its head, or it is
/// not the site's.
#[then("the page is drawn with the site's stylesheet")]
fn the_page_is_drawn_with_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    let link = the(&drawn, r#"head link[rel="stylesheet"]"#);
    assert_eq!(
        attribute(link, "href"),
        Some(ASSETS.url("site.css").as_str())
    );
}

/// The stylesheets the page links in its head other than the site's, in the order it links them.
fn own_stylesheets(drawn: &Html) -> Vec<ElementRef<'_>> {
    let sites = ASSETS.url("site.css");
    every(drawn, r#"head link[rel="stylesheet"]"#)
        .into_iter()
        .filter(|link| attribute(*link, "href") != Some(sites.as_str()))
        .collect()
}

/// Checks that the page links the stylesheet at `address`, besides the site's.
///
/// # Panics
///
/// Where nothing has been drawn, or the page links no stylesheet of its own but the one at
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page links the stylesheet {string}")]
fn the_page_links_the_stylesheet(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let linked: Vec<_> = own_stylesheets(&drawn)
        .into_iter()
        .filter_map(|link| attribute(link, "href"))
        .collect();
    assert_eq!(linked, [address.as_str()]);
}

/// Checks that the page's own stylesheet comes after the site's, so that its rules win.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not one stylesheet of its own besides the site's,
/// or its own comes first.
#[then("the page's own stylesheet comes after the site's stylesheet")]
fn the_pages_own_stylesheet_comes_after_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    let links = every(&drawn, r#"head link[rel="stylesheet"]"#);
    let own = own_stylesheets(&drawn);
    assert_eq!(own.len(), 1, "The page has not one stylesheet of its own.");
    let sites = ASSETS.url("site.css");
    let at = |wanted: Option<&str>| {
        links
            .iter()
            .position(|link| attribute(*link, "href") == wanted)
            .expect("The stylesheet is linked.")
    };
    assert!(at(attribute(own[0], "href")) > at(Some(sites.as_str())));
}

/// Checks that the page has no rules written into it, which its policy would refuse.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a style element.
#[then("the page has no rules written into it")]
fn the_page_has_no_rules_written_into_it(page: &mut Page) {
    none(&page.drawn(), "style");
}

/// Checks that the page links no stylesheet but the site's.
///
/// # Panics
///
/// Where nothing has been drawn, or the page links another stylesheet.
#[then("the page links no stylesheet of its own")]
fn the_page_links_no_stylesheet_of_its_own(page: &mut Page) {
    assert_eq!(own_stylesheets(&page.drawn()).len(), 0);
}

/// Checks that the page's head has the script that sizes the text to the reader's choice.
///
/// # Panics
///
/// Where nothing has been drawn, or no script in the head is the one that sizes the text.
#[then("the head has the script that sizes the text")]
fn the_head_has_the_script_that_sizes_the_text(page: &mut Page) {
    let script = Html::parse_fragment(TEXT_SIZE_SCRIPT);
    let sizing = the(&script, "script").text().collect::<String>();
    let drawn = page.drawn();
    assert!(
        every(&drawn, "head script")
            .into_iter()
            .any(|script| script.text().collect::<String>() == sizing),
        "The head has no script that sizes the text."
    );
}

/// Checks that the page loads the web analytics.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one script that loads the web
/// analytics.
#[then("the page carries the web analytics")]
fn the_page_carries_the_web_analytics(page: &mut Page) {
    the(
        &page.drawn(),
        r#"script[src="https://static.cloudflareinsights.com/beacon.min.js"]"#,
    );
}

// What is in a noscript is read as words by a parser that runs scripts, as a browser with
// scripting does, so it is read again as markup.
/// Checks that a reader without scripting is sent on to `path` at once.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one noscript in its head, or it does
/// not hold exactly one refresh, or the refresh does not send the reader to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a reader without scripting is sent to {string}")]
fn a_reader_without_scripting_is_sent_to(page: &mut Page, path: String) {
    let drawn = page.drawn();
    let inside = Html::parse_fragment(&the(&drawn, "head noscript").text().collect::<String>());
    let refresh = the(&inside, r#"meta[http-equiv="refresh"]"#);
    assert_eq!(
        attribute(refresh, "content"),
        Some(format!("0; url={path}").as_str())
    );
}

/// Checks that the page sends a reader without scripting nowhere.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a noscript.
#[then("a reader without scripting is sent nowhere")]
fn a_reader_without_scripting_is_sent_nowhere(page: &mut Page) {
    none(&page.drawn(), "noscript");
}

/// Checks that the page's panel says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one panel in its main part, or it does
/// not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the panel says {string}")]
fn the_panel_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main .panel")), words);
}

/// Checks that the page has no panel.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a panel.
#[then("the page has no panel")]
fn the_page_has_no_panel(page: &mut Page) {
    none(&page.drawn(), ".panel");
}

/// Checks that the page's content says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one main content, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the content says {string}")]
fn the_content_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main#content")), words);
}

/// Checks that the panel has emphasis on `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or nothing emphasised in the panel says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the panel has emphasis on {string}")]
fn the_panel_has_emphasis_on(page: &mut Page, words: String) {
    assert!(says(&page.drawn(), "main .panel em", &words));
}
