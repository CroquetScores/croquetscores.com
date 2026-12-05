// The steps of markdown.feature, carried out against rust/crates/web/src/markdown.rs. Not a
// harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
// (AI.md section 1).
use croquetscores_web::markdown::markdown_without_html;
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};
use scraper::{ElementRef, Html, Selector};

#[derive(Debug, Default, World)]
struct Drawing {
    markdown: String,
    drawn: Option<String>,
}

impl Drawing {
    // What was drawn, read as a browser reads it, so that a step asks what is there and not
    // where a space falls in the markup.
    fn drawn(&self) -> Html {
        Html::parse_fragment(self.drawn.as_deref().expect("Nothing has been drawn."))
    }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|_| panic!("{css} is a selector."))
}

// The words an element says, with every run of white space as one space, as a reader sees them.
fn words_of(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn links(drawn: &Html) -> Vec<ElementRef<'_>> {
    drawn.select(&selector("a")).collect()
}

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

#[given(expr = "the Markdown:")]
fn the_markdown_written_out(world: &mut Drawing, step: &Step) {
    world.markdown = step
        .docstring
        .clone()
        .expect("The Markdown is written out.");
}

#[when("it is drawn")]
fn it_is_drawn(world: &mut Drawing) {
    world.drawn = Some(markdown_without_html(&world.markdown));
}

#[then(expr = "it has {string} in bold")]
fn it_has_in_bold(world: &mut Drawing, words: String) {
    let drawn = world.drawn();
    let bold: Vec<String> = drawn.select(&selector("strong")).map(words_of).collect();
    assert!(
        bold.contains(&words),
        "{words} is not in bold; {bold:?} is."
    );
}

#[then(expr = "it has {string} in italics")]
fn it_has_in_italics(world: &mut Drawing, words: String) {
    let drawn = world.drawn();
    let italic: Vec<String> = drawn.select(&selector("em")).map(words_of).collect();
    assert!(
        italic.contains(&words),
        "{words} is not in italics; {italic:?} is."
    );
}

#[then("it has nothing in bold")]
fn it_has_nothing_in_bold(world: &mut Drawing) {
    let drawn = world.drawn();
    assert_eq!(drawn.select(&selector("strong, b")).count(), 0);
}

#[then(expr = "the link {string} leads to {string}")]
fn the_link_leads_to(world: &mut Drawing, words: String, address: String) {
    let drawn = world.drawn();
    assert_eq!(
        link(&drawn, &words).value().attr("href"),
        Some(address.as_str())
    );
}

#[then(expr = "the link {string} is marked {string}")]
fn the_link_is_marked(world: &mut Drawing, words: String, mark: String) {
    let drawn = world.drawn();
    let rel = link(&drawn, &words).value().attr("rel").unwrap_or_default();
    assert!(
        rel.split_whitespace().any(|each| each == mark),
        "The link {words} is marked {rel:?}."
    );
}

#[then("it has no link")]
fn it_has_no_link(world: &mut Drawing) {
    assert_eq!(links(&world.drawn()).len(), 0);
}

#[then(expr = "it has a numbered list of {int} items")]
fn it_has_a_numbered_list_of(world: &mut Drawing, items: usize) {
    let drawn = world.drawn();
    let lists: Vec<ElementRef<'_>> = drawn.select(&selector("ol")).collect();
    assert_eq!(lists.len(), 1, "There is not one numbered list.");
    assert_eq!(lists[0].select(&selector("li")).count(), items);
}

#[then(expr = "it has {int} line break")]
fn it_has_line_breaks(world: &mut Drawing, breaks: usize) {
    assert_eq!(world.drawn().select(&selector("br")).count(), breaks);
}

#[then(expr = "it says {string}")]
fn it_says(world: &mut Drawing, words: String) {
    assert_eq!(words_of(world.drawn().root_element()), words);
}

#[then(expr = "the picture is described as {string}")]
fn the_picture_is_described_as(world: &mut Drawing, description: String) {
    let drawn = world.drawn();
    let pictures: Vec<ElementRef<'_>> = drawn.select(&selector("img")).collect();
    assert_eq!(pictures.len(), 1, "There is not one picture.");
    assert_eq!(pictures[0].value().attr("alt"), Some(description.as_str()));
}

#[then("it has no script")]
fn it_has_no_script(world: &mut Drawing) {
    assert_eq!(world.drawn().select(&selector("script")).count(), 0);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Drawing::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/markdown.feature"
    )));
}
