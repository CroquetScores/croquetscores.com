//! The steps of `markdown.feature`, carried out against `src/crates/web/src/writing/markdown.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use crate::drawn;

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use croquetscores_domain::tournaments::value_objects::{comment_text, manager_note_description};
use croquetscores_web::writing::markdown::{comment_drawn, markdown_without_html};
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};
use drawn::{selector, words_of};
use scraper::{ElementRef, Html};

/// The Markdown a scenario wrote, what it was drawn as, and how long drawing it took.
#[derive(Debug, Default, World)]
struct Drawing {
    markdown: String,
    drawn: Option<String>,
    took: Option<Duration>,
}

/// How long a drawing is waited for: far more than any scenario allows.
const WAITED_FOR: Duration = Duration::from_secs(60);

/// Draws the Markdown with `draw`, and how long it took.
///
/// On a thread of its own, so that a drawing that has gone wrong fails its scenario in a minute
/// rather than holding up every scenario after it: the thread is left to finish, and ends with
/// the run. Until it does it takes a core, so where one drawing is given up on, those
/// timed after it are slower than they would be, and may fail with it: the first to fail is the
/// one to look at.
///
/// # Panics
///
/// Where drawing panics.
fn draw(world: &mut Drawing, draw: fn(&str) -> String) {
    let markdown = world.markdown.clone();
    let (drawn, received) = mpsc::channel();
    let started = Instant::now();
    thread::spawn(move || {
        // Nothing is waiting for it any longer where the scenario has given up.
        drawn.send(draw(&markdown)).ok();
    });
    world.drawn = match received.recv_timeout(WAITED_FOR) {
        Ok(drawn) => Some(drawn),
        Err(RecvTimeoutError::Timeout) => None,
        Err(RecvTimeoutError::Disconnected) => panic!("Drawing the Markdown panicked."),
    };
    world.took = Some(started.elapsed());
}

/// `line` written over and over, and `ending` after each, to as many characters as `most` lets
/// it be, counted as a reader counts them, as the limit is.
fn written_over_and_over(line: &str, ending: &str, most: usize) -> String {
    let each = format!("{line}{ending}");
    each.repeat(most / each.chars().count())
}

impl Drawing {
    /// What was drawn, read as a browser reads it, so that a step asks what is there and not
    /// where a space falls in the markup.
    ///
    /// # Panics
    ///
    /// Where nothing has been drawn, or drawing it was given up on.
    fn drawn(&self) -> Html {
        Html::parse_fragment(
            self.drawn
                .as_deref()
                .expect("Nothing has been drawn, or drawing it was given up on."),
        )
    }
}

/// The links in what was drawn.
///
/// # Panics
///
/// As `selector` does, which is never: the selector is fixed.
fn links(drawn: &Html) -> Vec<ElementRef<'_>> {
    drawn.select(&selector("a")).collect()
}

/// The link in what was drawn that says `words`.
///
/// # Panics
///
/// Where no link says `words`.
fn link<'a>(drawn: &'a Html, words: &str) -> ElementRef<'a> {
    links(drawn)
        .into_iter()
        .find(|link| words_of(*link) == words)
        .unwrap_or_else(|| panic!("No link says {words}."))
}

#[given(expr = "the Markdown {string}")]
fn the_markdown(world: &mut Drawing, markdown: String) {
    world.markdown = markdown;
}

/// Takes the Markdown written out beneath the step.
///
/// # Panics
///
/// Where the step has no Markdown written out beneath it.
#[given(expr = "the Markdown:")]
fn the_markdown_written_out(world: &mut Drawing, step: &Step) {
    world.markdown = step
        .docstring
        .clone()
        .expect("The Markdown is written out.");
}

/// Writes `line` over and over, each on a line of its own, to the longest a comment may be, or a
/// manager's note.
///
/// # Panics
///
/// Where it is to the longest of anything but a comment or a note.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the line {string} written over and over, to the longest a {word} may be")]
fn the_line_written_over_and_over(world: &mut Drawing, line: String, written: String) {
    world.markdown = written_over_and_over(&line, "\n", most_characters_of(&written));
}

/// Writes `words` over and over, one after another, to the longest a comment may be, or a
/// manager's note.
///
/// # Panics
///
/// Where it is to the longest of anything but a comment or a note.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the words {string} written over and over, to the longest a {word} may be")]
fn the_words_written_over_and_over(world: &mut Drawing, words: String, written: String) {
    world.markdown = written_over_and_over(&words, "", most_characters_of(&written));
}

/// The most characters `written`, a comment or a note, may have.
///
/// # Panics
///
/// Where `written` is neither.
fn most_characters_of(written: &str) -> usize {
    match written {
        "comment" => comment_text::MOST_CHARACTERS,
        "note" => manager_note_description::MOST_CHARACTERS,
        other => panic!("Nothing is known of how long a {other} may be."),
    }
}

/// Draws the Markdown as the site would, with no markup of its own let through.
///
/// # Panics
///
/// Where drawing panics, which it never does in practice.
#[when("it is drawn")]
fn it_is_drawn(world: &mut Drawing) {
    draw(world, markdown_without_html);
}

/// Draws the Markdown as the site draws a commentary's comment.
///
/// # Panics
///
/// Where drawing panics.
#[when("it is drawn as a comment")]
fn it_is_drawn_as_a_comment(world: &mut Drawing) {
    draw(world, comment_drawn);
}

/// Checks that `words` are drawn in bold.
///
/// # Panics
///
/// Where `words` are not in bold, or nothing has been drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it has {string} in bold")]
fn it_has_in_bold(world: &mut Drawing, words: String) {
    let drawn = world.drawn();
    let bold: Vec<String> = drawn.select(&selector("strong")).map(words_of).collect();
    assert!(
        bold.contains(&words),
        "{words} is not in bold; {bold:?} is."
    );
}

/// Checks that `words` are drawn in italics.
///
/// # Panics
///
/// Where `words` are not in italics, or nothing has been drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it has {string} in italics")]
fn it_has_in_italics(world: &mut Drawing, words: String) {
    let drawn = world.drawn();
    let italic: Vec<String> = drawn.select(&selector("em")).map(words_of).collect();
    assert!(
        italic.contains(&words),
        "{words} is not in italics; {italic:?} is."
    );
}

/// Checks that nothing is drawn in bold.
///
/// # Panics
///
/// Where something is in bold, or nothing has been drawn.
#[then("it has nothing in bold")]
fn it_has_nothing_in_bold(world: &mut Drawing) {
    let drawn = world.drawn();
    assert_eq!(drawn.select(&selector("strong, b")).count(), 0);
}

/// Checks where the link that says `words` leads.
///
/// # Panics
///
/// Where the link does not lead to `address`, or no link says `words`, or nothing has been
/// drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the link {string} leads to {string}")]
fn the_link_leads_to(world: &mut Drawing, words: String, address: String) {
    let drawn = world.drawn();
    assert_eq!(
        link(&drawn, &words).value().attr("href"),
        Some(address.as_str())
    );
}

/// Checks that the link that says `words` is marked `mark`.
///
/// # Panics
///
/// Where the link is not marked `mark`, or no link says `words`, or nothing has been drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the link {string} is marked {string}")]
fn the_link_is_marked(world: &mut Drawing, words: String, mark: String) {
    let drawn = world.drawn();
    let rel = link(&drawn, &words).value().attr("rel").unwrap_or_default();
    assert!(
        rel.split_whitespace().any(|each| each == mark),
        "The link {words} is marked {rel:?}."
    );
}

/// Checks that nothing drawn is a link.
///
/// # Panics
///
/// Where something drawn is a link, or nothing has been drawn.
#[then("it has no link")]
fn it_has_no_link(world: &mut Drawing) {
    assert_eq!(links(&world.drawn()).len(), 0);
}

/// Checks that one numbered list is drawn, with `items` items.
///
/// # Panics
///
/// Where there is not exactly one numbered list, or it does not have `items` items, or nothing
/// has been drawn.
#[then(expr = "it has a numbered list of {int} items")]
fn it_has_a_numbered_list_of(world: &mut Drawing, items: usize) {
    let drawn = world.drawn();
    let lists: Vec<ElementRef<'_>> = drawn.select(&selector("ol")).collect();
    assert_eq!(lists.len(), 1, "There is not one numbered list.");
    assert_eq!(lists[0].select(&selector("li")).count(), items);
}

/// Checks how many line breaks are drawn.
///
/// # Panics
///
/// Where there are not `breaks` line breaks, or nothing has been drawn.
#[then(expr = "it has {int} line break")]
fn it_has_line_breaks(world: &mut Drawing, breaks: usize) {
    assert_eq!(world.drawn().select(&selector("br")).count(), breaks);
}

/// Checks the words drawn, as a reader sees them.
///
/// # Panics
///
/// Where what is drawn does not say `words`, or nothing has been drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it says {string}")]
fn it_says(world: &mut Drawing, words: String) {
    assert_eq!(words_of(world.drawn().root_element()), words);
}

/// Checks that one picture is drawn, described as `description`.
///
/// # Panics
///
/// Where there is not exactly one picture, or it is not described as `description`, or nothing
/// has been drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the picture is described as {string}")]
fn the_picture_is_described_as(world: &mut Drawing, description: String) {
    let drawn = world.drawn();
    let pictures: Vec<ElementRef<'_>> = drawn.select(&selector("img")).collect();
    assert_eq!(pictures.len(), 1, "There is not one picture.");
    assert_eq!(pictures[0].value().attr("alt"), Some(description.as_str()));
}

/// Checks that nothing drawn is a script.
///
/// # Panics
///
/// Where something drawn is a script, or nothing has been drawn.
#[then("it has no script")]
fn it_has_no_script(world: &mut Drawing) {
    assert_eq!(world.drawn().select(&selector("script")).count(), 0);
}

/// Checks that the Markdown was drawn, and within `seconds`.
///
/// # Panics
///
/// Where it took longer, or was given up on, or nothing has been drawn.
#[then(expr = "it is drawn within {int} seconds")]
fn it_is_drawn_within(world: &mut Drawing, seconds: u64) {
    let took = world.took.expect("Nothing has been drawn.");
    assert!(
        world.drawn.is_some(),
        "It was not drawn within {} seconds, and was given up on.",
        WAITED_FOR.as_secs()
    );
    assert!(
        took <= Duration::from_secs(seconds),
        "It took {took:?} to draw, where {seconds} seconds were allowed."
    );
}

/// What the runner carries out of these steps: `markdown.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Drawing>("specs/web-units/writing/markdown.feature")
}
