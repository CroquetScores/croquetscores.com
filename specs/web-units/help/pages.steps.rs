//! The steps of `help/pages.feature`, carried out against `src/crates/web/src/help/pages.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use croquetscores_web::help::pages::{ConvertedHelpPage, convert_help_page};
use cucumber::{World, given, then, when};

/// The help page a scenario wrote, and what it was converted to.
#[derive(Debug, Default, World)]
struct Help {
    written: Option<Written>,
    converted: Option<ConvertedHelpPage>,
}

/// A help page as it is written, and where it is among its language's files.
#[derive(Debug)]
struct Written {
    source: String,
    at: String,
}

impl Help {
    /// The page as it was converted.
    ///
    /// # Panics
    ///
    /// Where no help page has been converted.
    fn converted(&self) -> &ConvertedHelpPage {
        self.converted
            .as_ref()
            .expect("No help page was converted.")
    }

    /// Every heading of the page as it is written out, each as what is said of it where it
    /// opens, which is its bookmark or nothing, and the words it shows.
    ///
    /// # Panics
    ///
    /// Where no help page has been converted.
    fn headings_shown(&self) -> Vec<(&str, &str)> {
        let mut headings = Vec::new();
        let mut rest = self.converted().html.as_str();
        while let Some(opening) = rest.find("<h") {
            rest = &rest[opening + "<h".len()..];
            let Some(level) = rest.chars().next().filter(char::is_ascii_digit) else {
                continue;
            };
            let Some((said, after)) = rest[level.len_utf8()..].split_once('>') else {
                break;
            };
            let Some((words, after)) = after.split_once(&format!("</h{level}>")) else {
                break;
            };
            headings.push((said, words));
            rest = after;
        }
        headings
    }

    /// What is said of the heading showing `words` where it opens.
    ///
    /// # Panics
    ///
    /// Where the page has no heading showing `words`, or no help page has been converted.
    fn said_of_heading(&self, words: &str) -> &str {
        self.headings_shown()
            .into_iter()
            .find(|(_, shown)| *shown == words)
            .unwrap_or_else(|| {
                panic!(
                    "The page has no heading {words:?}: {}",
                    self.converted().html
                )
            })
            .0
    }
}

/// A page written with nothing said of where it is among the files is the first page of a
/// language, whose links are then read from the top.
const FIRST_PAGE: &str = "index.md";

#[given(expr = "help page {string}")]
fn help_page(world: &mut Help, source: String) {
    world.written = Some(Written {
        source,
        at: FIRST_PAGE.to_owned(),
    });
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "help page {string} followed by {string}")]
fn help_page_followed_by(world: &mut Help, first: String, second: String) {
    world.written = Some(Written {
        source: format!("{first}\n\n{second}"),
        at: FIRST_PAGE.to_owned(),
    });
}

#[given(expr = "help page {string} at {string}")]
fn help_page_at(world: &mut Help, source: String, at: String) {
    world.written = Some(Written { source, at });
}

/// Converts the help page the scenario wrote.
///
/// # Panics
///
/// Where the scenario has written no help page.
#[when(expr = "the help page is converted")]
fn the_help_page_is_converted(world: &mut Help) {
    let page = world.written.as_ref().expect("No help page was written.");
    world.converted = Some(convert_help_page(&page.source, &page.at));
}

/// Checks that the page has a heading showing `heading`.
///
/// # Panics
///
/// Where the page has no such heading, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page has the heading {string}")]
fn the_page_has_the_heading(world: &mut Help, heading: String) {
    world.said_of_heading(&heading);
}

/// Checks the bookmark of the heading showing `heading`.
///
/// # Panics
///
/// Where the heading's bookmark is not `bookmark`, or the page has no such heading, or no help
/// page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the heading {string} has the bookmark {string}")]
fn the_heading_has_the_bookmark(world: &mut Help, heading: String, bookmark: String) {
    assert_eq!(
        world.said_of_heading(&heading),
        format!(" id=\"{bookmark}\"")
    );
}

/// Checks that the heading showing `heading` has no bookmark.
///
/// # Panics
///
/// Where the heading has something said of it, or the page has no such heading, or no help page
/// has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the heading {string} has no bookmark")]
fn the_heading_has_no_bookmark(world: &mut Help, heading: String) {
    assert_eq!(world.said_of_heading(&heading), "");
}

/// Checks the title of the page.
///
/// # Panics
///
/// Where the title is not `title`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the title of the page is {string}")]
fn the_title_of_the_page_is(world: &mut Help, title: String) {
    assert_eq!(world.converted().title, title);
}

/// Checks that the page holds no script.
///
/// # Panics
///
/// Where the page holds a script, or no help page has been converted.
#[then(expr = "the page has no script")]
fn the_page_has_no_script(world: &mut Help) {
    let html = &world.converted().html;
    assert!(!html.contains("<script"), "{html}");
}

/// Checks that the page has a link to `to`.
///
/// # Panics
///
/// Where the page does not link to `to`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page links to {string}")]
fn the_page_links_to(world: &mut Help, to: String) {
    let html = &world.converted().html;
    assert!(
        html.contains(&format!("href=\"{to}\"")),
        "The page does not link to {to}: {html}"
    );
}

/// Checks that the page shows the picture at `picture`.
///
/// # Panics
///
/// Where the page does not show the picture, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page shows the picture {string}")]
fn the_page_shows_the_picture(world: &mut Help, picture: String) {
    let html = &world.converted().html;
    assert!(
        html.contains(&format!("src=\"{picture}\"")),
        "The page does not show {picture}: {html}"
    );
}

// What the build checks ------------------------------------------------------------------------

/// Checks that the page lists a link to the page the help names `name`.
///
/// # Panics
///
/// Where the page lists no link to it, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page lists a link to {string}")]
fn the_page_lists_a_link_to(world: &mut Help, name: String) {
    let listed = &world.converted().pages_linked_to;
    assert!(listed.contains(&name), "{listed:?}");
}

/// Checks that the page lists a link to the first page of the help, which the help names "".
///
/// # Panics
///
/// Where the page lists no link to it, or no help page has been converted.
#[then(expr = "the page lists a link to the first page")]
fn the_page_lists_a_link_to_the_first_page(world: &mut Help) {
    let listed = &world.converted().pages_linked_to;
    assert!(listed.iter().any(String::is_empty), "{listed:?}");
}

/// Checks that the page lists no links.
///
/// # Panics
///
/// Where the page lists one, or no help page has been converted.
#[then(expr = "the page lists no links")]
fn the_page_lists_no_links(world: &mut Help) {
    assert_eq!(world.converted().pages_linked_to, Vec::<String>::new());
}

/// Checks that the page lists the picture the help names `name`.
///
/// # Panics
///
/// Where the page does not list it, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page lists the picture {string}")]
fn the_page_lists_the_picture(world: &mut Help, name: String) {
    let listed = &world.converted().images_shown;
    assert!(listed.contains(&name), "{listed:?}");
}

/// Checks the date the page says it was released.
///
/// # Panics
///
/// Where the page does not say it was released on `date`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page says it was released on {string}")]
fn the_page_says_it_was_released_on(world: &mut Help, date: String) {
    assert_eq!(world.converted().released.as_deref(), Some(date.as_str()));
}

/// Checks that the page does not say when it was released.
///
/// # Panics
///
/// Where it does, or no help page has been converted.
#[then(expr = "the page does not say when it was released")]
fn the_page_does_not_say_when_it_was_released(world: &mut Help) {
    assert_eq!(world.converted().released, None);
}

// Headings and words ---------------------------------------------------------------------------

/// The heading listed at `at` among the page's headings, counted from nought.
///
/// # Panics
///
/// Where no help page has been converted.
fn heading_listed(world: &Help, at: usize) -> Option<&str> {
    world.converted().headings.get(at).map(String::as_str)
}

/// Checks the first of the headings listed for the page.
///
/// # Panics
///
/// Where the first heading listed is not `heading`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first heading listed is {string}")]
fn the_first_heading_listed_is(world: &mut Help, heading: String) {
    assert_eq!(heading_listed(world, 0), Some(heading.as_str()));
}

/// Checks the second of the headings listed for the page.
///
/// # Panics
///
/// Where the second heading listed is not `heading`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second heading listed is {string}")]
fn the_second_heading_listed_is(world: &mut Help, heading: String) {
    assert_eq!(heading_listed(world, 1), Some(heading.as_str()));
}

/// Checks the whole text of the page, as it is searched.
///
/// # Panics
///
/// Where the text is not `text`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the text of the page is {string}")]
fn the_text_of_the_page_is(world: &mut Help, text: String) {
    assert_eq!(world.converted().text, text);
}

/// Checks that the text of the page holds `words`.
///
/// # Panics
///
/// Where the text does not hold `words`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the text of the page says {string}")]
fn the_text_of_the_page_says(world: &mut Help, words: String) {
    let text = &world.converted().text;
    assert!(text.contains(&words), "{text}");
}

/// Checks that the text of the page does not hold `words`.
///
/// # Panics
///
/// Where the text holds `words`, or no help page has been converted.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the text of the page does not say {string}")]
fn the_text_of_the_page_does_not_say(world: &mut Help, words: String) {
    let text = &world.converted().text;
    assert!(!text.contains(&words), "{text}");
}

/// What the runner carries out of these steps: `help/pages.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Help>("specs/web-units/help/pages.feature")
}
