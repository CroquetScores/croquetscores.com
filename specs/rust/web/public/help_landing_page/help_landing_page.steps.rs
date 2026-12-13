//! The first page of the help, in a real browser: its search box, its popular questions and its
//! subject cards, as a reader sees them and reaches them. The TypeScript steps are
//! `specs/web/public/help-landing-page/helpLandingPage.steps.ts`.
use std::path::PathBuf;
use std::sync::Mutex;

use cucumber::{given, then, when};
use playwright_rs::protocol::{ColorScheme, EmulateMediaOptions, FilterOptions, GetByRoleOptions};
use playwright_rs::{AriaRole, BoundingBox, Locator, Viewport};
use serde_json::{Value, json};

use crate::support::evaluate_with::evaluate_with;
use crate::support::languages::unmarked;
use crate::support::pages::wait_for_address;
use crate::support::site::{random_hex, site_told};
use crate::support::world::WebWorld;

// Found as the stylesheet finds them, by the bookmark of the heading each list follows
// (`help_pages.feature`).
const POPULAR: &str = "#popular-questions + ul";
const CARDS: &str = "#subjects + ul";

// The keyboard is given up on after this many stops, which is far more than the page has before
// its cards: a page whose cards cannot be reached would otherwise be looked for for ever.
const MOST_STOPS: usize = 100;

/// How the site answered the address the help was opened at, where it answered.
struct Status(Option<u16>);

// The folders the scenarios made for a site to read its help from, taken away with the run.
static MADE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Takes away the folders the run made, once its scenarios are over.
pub fn after_all() {
    for folder in MADE.lock().expect("the folders made").drain(..) {
        // A folder already gone is as good as one taken away.
        let _ = std::fs::remove_dir_all(folder);
    }
}

async fn goto(world: &WebWorld, address: &str) -> Option<u16> {
    world
        .page()
        .goto(&format!("{}{address}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{address} would not open: {failure}"))
        .map(|response| response.status())
}

async fn box_of(found: &Locator, what: &str) -> BoundingBox {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not on the page."))
}

async fn count_of(world: &WebWorld, selector: &str) -> usize {
    world
        .page()
        .locator(selector)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be counted: {failure}"))
}

async fn wait_for_load(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[given(expr = "a screen {int} pixels wide")]
async fn a_screen_pixels_wide(world: &mut WebWorld, width: u32) {
    world
        .page()
        .set_viewport_size(Viewport { width, height: 900 })
        .await
        .expect("the window made that wide");
}

#[when("the first page of the help is opened in the browser")]
async fn the_first_page_of_the_help_is_opened_in_the_browser(world: &mut WebWorld) {
    goto(world, "/help").await;
}

#[when(expr = "the help is opened at {string}")]
async fn the_help_is_opened_at(world: &mut WebWorld, address: String) {
    let status = goto(world, &address).await;
    world.keep(Status(status));
}

#[then("that address is answered with a page")]
async fn that_address_is_answered_with_a_page(world: &mut WebWorld) {
    let status = world.kept::<Status>().and_then(|Status(status)| *status);
    assert_eq!(status, Some(200));
}

async fn top_of(world: &WebWorld, selector: &str) -> f64 {
    box_of(&world.page().locator(selector).first(), selector)
        .await
        .y
}

// The popular questions ----------------------------------------------------------------------

#[then("the popular questions come after the search box")]
async fn the_popular_questions_come_after_the_search_box(world: &mut WebWorld) {
    let search = top_of(world, ".help-search").await;
    let popular = top_of(world, POPULAR).await;
    assert!(
        search < popular,
        "The search box is {search} down and the popular questions {popular}."
    );
}

#[then(expr = "there are {int} popular questions")]
async fn there_are_popular_questions(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(world, &format!("{POPULAR} a")).await, count);
}

#[when(expr = "the popular question {string} is followed")]
async fn the_popular_question_is_followed(world: &mut WebWorld, question: String) {
    world
        .page()
        .locator(format!("{POPULAR} a"))
        .filter(FilterOptions::default().has_text(question.as_str()))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{question} could not be followed: {failure}"));
    wait_for_load(world).await;
}

#[then(expr = "the article is called {string}")]
async fn the_article_is_called(world: &mut WebWorld, title: String) {
    let said = world
        .page()
        .locator("article.help h1")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The article's title could not be read: {failure}"));
    assert_eq!(said.trim(), title);
}

#[then(expr = "the address ends with {string}")]
async fn the_address_ends_with(world: &mut WebWorld, ending: String) {
    let at = world.page().url();
    assert!(at.ends_with(&ending), "{at}");
}

// The cards ----------------------------------------------------------------------------------

#[then(expr = "there are {int} subject cards")]
async fn there_are_subject_cards(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(world, &format!("{CARDS} li")).await, count);
}

fn link_called(world: &WebWorld, subject: &str) -> Locator {
    world.page().get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(subject).exact(true)),
    )
}

fn card_called(world: &WebWorld, subject: &str) -> Locator {
    world
        .page()
        .locator(format!("{CARDS} li"))
        .filter(FilterOptions::default().has(link_called(world, subject)))
}

#[when(expr = "the card {string} is followed")]
async fn the_card_is_followed(world: &mut WebWorld, subject: String) {
    link_called(world, &subject)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{subject} could not be followed: {failure}"));
    wait_for_load(world).await;
}

// By the mouse at the middle of the words and not by a click on them, which refuses to press what
// something lies over: the link is spread over the whole card, and that is what is being found
// out.
#[when(expr = "the words under the title of the card {string} are pressed")]
async fn the_words_under_the_title_of_the_card_are_pressed(world: &mut WebWorld, subject: String) {
    let words = card_called(world, &subject).locator("p").nth(1);
    // Brought into view first: the mouse goes to a place on the screen, and the cards are below
    // the first screenful.
    words
        .scroll_into_view_if_needed()
        .await
        .unwrap_or_else(|failure| panic!("The card could not be brought into view: {failure}"));
    let found = words
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The words could not be measured: {failure}"))
        .expect("The card has no words under its title.");
    world
        .page()
        .mouse()
        .click(
            found.x + found.width / 2.0,
            found.y + found.height / 2.0,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The words could not be pressed: {failure}"));
    // A click that is not on a link has no navigation to wait for, so the wait is for leaving the
    // first page and fails there if it was not left.
    wait_for_address(world.page(), |url| url.path() != "/help").await;
}

#[then(expr = "the card {string} has words under its title")]
async fn the_card_has_words_under_its_title(world: &mut WebWorld, subject: String) {
    let words = card_called(world, &subject)
        .locator("p")
        .nth(1)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The card's words could not be read: {failure}"));
    assert!(
        !words.trim().is_empty(),
        "The card has no words under its title."
    );
}

// The keyboard -------------------------------------------------------------------------------

fn on_a_card(world: &WebWorld) -> Locator {
    world.page().locator(format!("{CARDS} li:focus-within"))
}

async fn tab(world: &WebWorld) {
    world
        .page()
        .keyboard()
        .press("Tab", None)
        .await
        .unwrap_or_else(|failure| panic!("The keyboard could not be pressed: {failure}"));
}

async fn is_on_a_card(world: &WebWorld) -> bool {
    on_a_card(world).count().await.expect("the cards counted") == 1
}

/// How many times the keyboard stopped on a card on its way through them.
struct StopsOnCards(usize);

#[when("the keyboard goes through the cards")]
async fn the_keyboard_goes_through_the_cards(world: &mut WebWorld) {
    let mut stops = 0;
    let mut reached = false;
    for _ in 0..MOST_STOPS {
        tab(world).await;
        if is_on_a_card(world).await {
            stops += 1;
            reached = true;
        } else if reached {
            break;
        }
    }
    world.keep(StopsOnCards(stops));
}

#[then(expr = "it stops {int} times")]
async fn it_stops_times(world: &mut WebWorld, times: usize) {
    let stops = world
        .kept::<StopsOnCards>()
        .map(|StopsOnCards(stops)| *stops);
    assert_eq!(stops, Some(times));
}

#[when("the keyboard goes to the first card")]
async fn the_keyboard_goes_to_the_first_card(world: &mut WebWorld) {
    for _ in 0..MOST_STOPS {
        tab(world).await;
        if is_on_a_card(world).await {
            return;
        }
    }
    panic!("The keyboard never reached a card.");
}

/// What `expression`, evaluated in the page, came to.
async fn evaluated(world: &WebWorld, expression: &str) -> Value {
    world
        .page()
        .evaluate::<(), Value>(expression, None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

/// `text` written as a string in a script, so that it is read as data.
fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

// Marked by an outline, which is what the stylesheet gives the card that has the keyboard in it,
// and which the page's own controls give theirs.
#[then("one card is marked as the one the keyboard is on")]
async fn one_card_is_marked_as_the_one_the_keyboard_is_on(world: &mut WebWorld) {
    assert_eq!(
        on_a_card(world).count().await.expect("the cards counted"),
        1
    );
    // An expression and not a function of the element, which the page does not hand a string it
    // is given: that read as nothing, and so as not "none".
    let outline = evaluated(
        world,
        &format!(
            "getComputedStyle(document.querySelector({})).outlineStyle",
            quoted(&format!("{CARDS} li:focus-within"))
        ),
    )
    .await;
    let outline = outline
        .as_str()
        .unwrap_or_else(|| panic!("The card's outline is {outline}, not a word."));
    assert_ne!(outline, "none");
}

// The screen ---------------------------------------------------------------------------------

async fn first_two(world: &WebWorld) -> (BoundingBox, BoundingBox) {
    let card = async |at: i32| {
        box_of(
            &world.page().locator(format!("{CARDS} li")).nth(at),
            &format!("Card {}", at + 1),
        )
        .await
    };
    (card(0).await, card(1).await)
}

#[then("the first two cards are side by side")]
async fn the_first_two_cards_are_side_by_side(world: &mut WebWorld) {
    let (first, second) = first_two(world).await;
    assert!((first.y - second.y).abs() < 2.0, "They are not on one row.");
    assert!(second.x > first.x, "The second is not beside the first.");
}

#[then("the first two cards are one above the other")]
async fn the_first_two_cards_are_one_above_the_other(world: &mut WebWorld) {
    let (first, second) = first_two(world).await;
    assert!(
        (first.x - second.x).abs() < 2.0,
        "They are not in one column."
    );
    assert!(
        second.y >= first.y + first.height - 1.0,
        "The second is not below."
    );
}

// What is not shown but is there -------------------------------------------------------------

const TITLE: &str = "h1";

// Hidden by being made one pixel, which a screen reader still reaches, and not by being taken out
// of the page, which it would not: the next scenario finds the title still there.
#[then("the title of the page is not shown")]
async fn the_title_of_the_page_is_not_shown(world: &mut WebWorld) {
    let found = world
        .page()
        .locator(TITLE)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The title could not be measured: {failure}"))
        .expect("The page has no title for a screen reader.");
    assert!(
        found.width <= 1.0 && found.height <= 1.0,
        "The title is shown."
    );
}

#[then(expr = "the page is titled {string}")]
async fn the_page_is_titled(world: &mut WebWorld, words: String) {
    let said = world
        .page()
        .locator(TITLE)
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The title could not be read: {failure}"));
    assert_eq!(said.as_deref().map(str::trim), Some(words.as_str()));
}

#[then(expr = "the article does not say {string}")]
async fn the_article_does_not_say(world: &mut WebWorld, words: String) {
    // What can be seen of it: a screen reader's own words are not a reader's.
    let said = world
        .page()
        .locator("article.help")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The article could not be read: {failure}"));
    assert!(!said.contains(&words), "{said}");
}

#[then("the search box shows no label")]
async fn the_search_box_shows_no_label(world: &mut WebWorld) {
    assert_eq!(count_of(world, "label[for='help-search-field']").await, 0);
}

#[then(expr = "the search box is called {string}")]
async fn the_search_box_is_called(world: &mut WebWorld, name: String) {
    let called = world
        .page()
        .locator("#help-search-field")
        .get_attribute("aria-label")
        .await
        .unwrap_or_else(|failure| panic!("The search box could not be read: {failure}"));
    assert_eq!(unmarked(&called.unwrap_or_default()), name);
}

// The headings -------------------------------------------------------------------------------

const PANEL_TITLE: &str = ".help-search-title";

#[then("the panel's title is a second level heading")]
async fn the_panels_title_is_a_second_level_heading(world: &mut WebWorld) {
    assert_eq!(count_of(world, &format!("h2{PANEL_TITLE}")).await, 1);
}

async fn size_of(world: &WebWorld, selector: &str) -> Value {
    evaluated(
        world,
        &format!(
            "getComputedStyle(document.querySelector({})).fontSize",
            quoted(selector)
        ),
    )
    .await
}

fn section(heading: &str) -> &'static str {
    match heading {
        "Popular questions" => "#popular-questions",
        _ => panic!("There is no heading {heading}."),
    }
}

#[then(expr = "the heading {string} is as large as the panel's title")]
async fn the_heading_is_as_large_as_the_panels_title(world: &mut WebWorld, heading: String) {
    let size = size_of(world, section(&heading)).await;
    assert!(size.is_string(), "The heading's size is {size}.");
    assert_eq!(size, size_of(world, PANEL_TITLE).await);
}

// Hidden and shown ---------------------------------------------------------------------------

#[then("the heading of the subjects is not shown")]
async fn the_heading_of_the_subjects_is_not_shown(world: &mut WebWorld) {
    let found = world
        .page()
        .locator("#subjects")
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be measured: {failure}"))
        .expect("The subjects have no heading for a screen reader.");
    assert!(
        found.width <= 1.0 && found.height <= 1.0,
        "The heading is shown."
    );
}

#[then("the page has a heading for the subjects")]
async fn the_page_has_a_heading_for_the_subjects(world: &mut WebWorld) {
    assert_eq!(count_of(world, "h2#subjects").await, 1);
}

// The card -----------------------------------------------------------------------------------

async fn style_of(world: &WebWorld, selector: &str, property: &str) -> String {
    let value = evaluated(
        world,
        &format!(
            "getComputedStyle(document.querySelector({}))[{}]",
            quoted(selector),
            quoted(property)
        ),
    )
    .await;
    value
        .as_str()
        .unwrap_or_else(|| panic!("{selector} has no {property}."))
        .to_owned()
}

const A_SUBJECT_CARD: &str = "#subjects + ul li";

#[then("the popular questions are the colour of a subject card")]
async fn the_popular_questions_are_the_colour_of_a_subject_card(world: &mut WebWorld) {
    let card = style_of(world, A_SUBJECT_CARD, "backgroundColor").await;
    assert_eq!(
        style_of(world, "#popular-questions", "backgroundColor").await,
        card
    );
    assert_eq!(style_of(world, POPULAR, "backgroundColor").await, card);
}

// What a list's alternate rows are painted with, found by painting something with it, so that the
// theme it is read in is the one the page is in.
#[then("a subject card is the colour of the alternating rows of a list")]
async fn a_subject_card_is_the_colour_of_the_alternating_rows_of_a_list(world: &mut WebWorld) {
    let rows = evaluated(
        world,
        "(() => { const row = document.createElement('div'); row.style.background = 'var(--surface)'; document.body.appendChild(row); const colour = getComputedStyle(row).backgroundColor; row.remove(); return colour; })()",
    )
    .await;
    let rows = rows
        .as_str()
        .unwrap_or_else(|| panic!("The rows are painted with {rows}, not a colour."));
    assert_eq!(
        style_of(world, A_SUBJECT_CARD, "backgroundColor").await,
        rows
    );
}

#[then("the popular questions have the corners of a subject card")]
async fn the_popular_questions_have_the_corners_of_a_subject_card(world: &mut WebWorld) {
    let corner = style_of(world, A_SUBJECT_CARD, "borderTopLeftRadius").await;
    assert_ne!(corner, "0px");
    // Whole at the top in its heading and at the bottom in its list, which are one card drawn in
    // two parts.
    for (selector, property) in [
        ("#popular-questions", "borderTopLeftRadius"),
        ("#popular-questions", "borderTopRightRadius"),
        (POPULAR, "borderBottomLeftRadius"),
        (POPULAR, "borderBottomRightRadius"),
    ] {
        assert_eq!(
            style_of(world, selector, property).await,
            corner,
            "{selector} {property}"
        );
    }
}

// The spacing --------------------------------------------------------------------------------

// What the page's own letters measure, which is what a rem is.
async fn rem_of(world: &WebWorld) -> f64 {
    evaluated(
        world,
        "parseFloat(getComputedStyle(document.documentElement).fontSize)",
    )
    .await
    .as_f64()
    .unwrap_or(f64::NAN)
}

async fn edges_of(world: &WebWorld, selector: &str) -> (f64, f64) {
    let found = box_of(&world.page().locator(selector).first(), selector).await;
    (found.y, found.y + found.height)
}

async fn assert_one_rem_apart(world: &WebWorld, below: &str, above: &str) {
    let apart = edges_of(world, below).await.0 - edges_of(world, above).await.1;
    let rem = rem_of(world).await;
    assert!(rem > 0.0, "The page's letters have no size.");
    // A pixel either way is how a box is rounded to the screen.
    assert!(
        (apart - rem).abs() <= 1.0,
        "It is {apart}px below, and 1rem is {rem}px."
    );
}

#[then("the popular questions are 1rem below the search box")]
async fn the_popular_questions_are_1rem_below_the_search_box(world: &mut WebWorld) {
    assert_one_rem_apart(world, "#popular-questions", ".help-search").await;
}

#[then("the subject cards are 1rem below the popular questions")]
async fn the_subject_cards_are_1rem_below_the_popular_questions(world: &mut WebWorld) {
    assert_one_rem_apart(world, CARDS, POPULAR).await;
}

// The search box's card ----------------------------------------------------------------------

const SEARCH_CARD: &str = ".help-search";

#[then("the search box is the colour of a subject card")]
async fn the_search_box_is_the_colour_of_a_subject_card(world: &mut WebWorld) {
    assert_eq!(
        style_of(world, SEARCH_CARD, "backgroundColor").await,
        style_of(world, A_SUBJECT_CARD, "backgroundColor").await
    );
}

#[then("the search box has the corners of a subject card")]
async fn the_search_box_has_the_corners_of_a_subject_card(world: &mut WebWorld) {
    let corner = style_of(world, A_SUBJECT_CARD, "borderTopLeftRadius").await;
    assert_ne!(corner, "0px");
    for property in [
        "borderTopLeftRadius",
        "borderTopRightRadius",
        "borderBottomLeftRadius",
        "borderBottomRightRadius",
    ] {
        assert_eq!(
            style_of(world, SEARCH_CARD, property).await,
            corner,
            "{property}"
        );
    }
}

// The words ----------------------------------------------------------------------------------

const BLACK: &str = "rgb(0, 0, 0)";

// The card is found by its link's name inside the page, since a string handed to an element is not
// given it (the outline's step found that out).
async fn words_of_card(world: &WebWorld, subject: &str) -> String {
    let read: Option<String> = evaluate_with(
        world.page(),
        // The subject reaches the page as data and is never spliced into code.
        r#"({ selector, subject }) => { const card = [...document.querySelectorAll(selector)].find((each) => each.querySelector("a")?.textContent === subject); return card === undefined ? null : getComputedStyle(card.querySelector("p + p")).color; }"#,
        &json!({ "selector": format!("{CARDS} li"), "subject": subject }),
    )
    .await;
    read.unwrap_or_else(|| panic!("There is no card called {subject}."))
}

#[then(expr = "the words under the title of the card {string} are black")]
async fn the_words_under_the_title_of_the_card_are_black(world: &mut WebWorld, subject: String) {
    assert_eq!(words_of_card(world, &subject).await, BLACK);
}

#[then(expr = "the words under the title of the card {string} are not black")]
async fn the_words_under_the_title_of_the_card_are_not_black(
    world: &mut WebWorld,
    subject: String,
) {
    assert_ne!(words_of_card(world, &subject).await, BLACK);
}

#[then(expr = "the heading {string} is black")]
async fn the_heading_is_black(world: &mut WebWorld, heading: String) {
    assert_eq!(style_of(world, section(&heading), "color").await, BLACK);
}

#[then("the panel's title is black")]
async fn the_panels_title_is_black(world: &mut WebWorld) {
    assert_eq!(style_of(world, PANEL_TITLE, "color").await, BLACK);
}

#[then("the words typed in the search box are black")]
async fn the_words_typed_in_the_search_box_are_black(world: &mut WebWorld) {
    assert_eq!(style_of(world, "#help-search-field", "color").await, BLACK);
}

async fn asks_for(world: &WebWorld, scheme: ColorScheme) {
    world
        .page()
        .emulate_media(EmulateMediaOptions::builder().color_scheme(scheme).build())
        .await
        .unwrap_or_else(|failure| panic!("The browser could not be told its colours: {failure}"));
}

// What a browser says it prefers, which is what the page goes by until the reader has chosen a
// theme of their own.
#[given("the reader's browser asks for dark colours")]
async fn the_readers_browser_asks_for_dark_colours(world: &mut WebWorld) {
    asks_for(world, ColorScheme::Dark).await;
}

// The order of the page ----------------------------------------------------------------------

#[then("the title of the page comes before the search box in the order of the page")]
async fn the_title_of_the_page_comes_before_the_search_box_in_the_order_of_the_page(
    world: &mut WebWorld,
) {
    let before = evaluated(
        world,
        r#"(() => { const title = document.querySelector("h1"); const box = document.querySelector(".help-search"); return title !== null && box !== null && Boolean(title.compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING); })()"#,
    )
    .await;
    assert_eq!(before, Value::Bool(true));
}

#[then(expr = "the page has {int} first level heading")]
async fn the_page_has_first_level_heading(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(world, "h1").await, count);
}

#[given("the reader's browser asks for light colours")]
async fn the_readers_browser_asks_for_light_colours(world: &mut WebWorld) {
    asks_for(world, ColorScheme::Light).await;
}

// Another page -------------------------------------------------------------------------------

// The site told to read the help from a folder of the scenario's own, with one page in it: a page
// that gives its headings the first page's bookmarks, with a list after one, which is what the
// cards are made of there.
#[given("a page of the help that uses the bookmarks of the first page")]
async fn a_page_of_the_help_that_uses_the_bookmarks_of_the_first_page(world: &mut WebWorld) {
    let folder = std::env::temp_dir().join(format!("croquet-help-{}", random_hex(6)));
    MADE.lock().expect("the folders made").push(folder.clone());
    let english = folder.join("en");
    tokio::fs::create_dir_all(&english)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", english.display()));
    let page = json!({
        "title": "Borrowed",
        "html": "<h1>Borrowed</h1>\n<h2 id=\"subjects\">Subjects</h2>\n<ul>\n<li>\n<p><a href=\"/help\">One</a></p>\n<p>Words.</p>\n</li>\n</ul>",
        "headings": ["Borrowed", "Subjects"],
        "text": "Words.",
    });
    let file = english.join("borrowed.json");
    tokio::fs::write(&file, page.to_string())
        .await
        .unwrap_or_else(|failure| panic!("{} could not be written: {failure}", file.display()));
    let told = folder.to_str().expect("a folder named in plain text");
    world.base_url = site_told(&[("TEST_HELP_DIRECTORY", told)]).await.base_url;
}

#[when("that page is opened in the browser")]
async fn that_page_is_opened_in_the_browser(world: &mut WebWorld) {
    goto(world, "/help/borrowed").await;
}

#[then(expr = "its heading {string} is shown")]
async fn its_heading_is_shown(world: &mut WebWorld, words: String) {
    let found = world
        .page()
        .locator("h2#subjects")
        .filter(FilterOptions::default().has_text(words.as_str()))
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be measured: {failure}"))
        .expect("The heading is not on the page.");
    assert!(
        found.width > 1.0 && found.height > 1.0,
        "The heading is clipped away."
    );
}

#[then("its list is not laid out as cards")]
async fn its_list_is_not_laid_out_as_cards(world: &mut WebWorld) {
    assert_ne!(style_of(world, "#subjects + ul", "display").await, "grid");
}
