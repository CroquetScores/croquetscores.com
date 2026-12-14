//! What a reader asks the help's search, through the website's own interface, through the panel
//! on the help's pages, and through the form a page without scripting sends
//! (`help_search.feature`). The pages searched are written by the scenario where it is about how
//! they are searched, as the build writes them, into a folder the site is told of. The TypeScript
//! was `specs/web/api/site/helpSearch.steps.ts`.
use std::path::PathBuf;
use std::sync::Mutex;

use cucumber::{given, then, when};
use playwright_rs::protocol::{Cookie, FilterOptions, WaitForOptions};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::support::browser::with_scripting;
use crate::support::control::{AccountToMake, encoded, make_account, session_for};
use crate::support::evaluate_with::evaluate_with;
use crate::support::http::client;
use crate::support::site::{random_hex, site_told};
use crate::support::world::WebWorld;

// The languages the help is written in, by the name of the folder it is kept in and the tag a
// reader asks for it by.
const TAGS: [(&str, &str); 3] = [("english", "en"), ("swedish", "sv"), ("welsh", "cy")];

fn tag_of(folder: &str) -> String {
    TAGS.iter()
        .find(|(name, _)| *name == folder)
        .unwrap_or_else(|| panic!("The specs do not know {folder}."))
        .1
        .to_owned()
}

/// A result the search found.
#[derive(Clone, Debug, Deserialize)]
struct Found {
    title: String,
    url: Option<String>,
}

/// What a scenario has said of the help, the reader and the question, and what the last asking
/// was answered with.
#[derive(Debug, Default)]
struct Scene {
    /// Where the pages the scenario wrote are, as the build writes them.
    folder: Option<PathBuf>,
    tag: Option<String>,
    signed_in: bool,
    question: Option<String>,
    /// The body as sent, where the scenario sends one that is not a question.
    body: Option<Value>,
    site: Option<String>,
    status: Option<u16>,
    error: Option<String>,
    results: Option<Vec<Found>>,
}

fn scene_of(world: &mut WebWorld) -> &mut Scene {
    assert!(
        world.kept::<Scene>().is_some(),
        "No site with help pages was named."
    );
    world.kept_mut::<Scene>()
}

fn scene_read(world: &WebWorld) -> &Scene {
    world
        .kept::<Scene>()
        .expect("No site with help pages was named.")
}

// The folders made, so that they are taken away when the scenarios are over.
static MADE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Takes away the folders the scenarios made, once they are over.
pub fn after_all() {
    for folder in MADE.lock().expect("the folders made").drain(..) {
        // A folder already gone is as good as one taken away.
        let _ = std::fs::remove_dir_all(folder);
    }
}

#[given("a site with help pages")]
async fn a_site_with_help_pages(world: &mut WebWorld) {
    let folder = std::env::temp_dir().join(format!("croquet-help-{}", random_hex(6)));
    tokio::fs::create_dir_all(&folder)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", folder.display()));
    MADE.lock().expect("the folders made").push(folder.clone());
    world.keep(Scene {
        folder: Some(folder),
        ..Scene::default()
    });
}

// The help as the build wrote it, for a scenario that is about what the help says and not about
// how it is searched. A site is started for it, told no folder of pages to search, since the
// index of what is searched is kept in the run's one database, and a scenario that searched pages
// of its own has left them in it. Starting a site makes the index again from the help it reads,
// so the help as written is what is found, whatever was searched before.
#[given("a site with the English help as written")]
async fn a_site_with_the_english_help_as_written(world: &mut WebWorld) {
    world.base_url = site_told(&[("TEST_HELP_SEARCH_DIRECTORY", "")])
        .await
        .base_url;
    world.keep(Scene::default());
}

// A page as the build writes it: a file of its own beneath its language's folder, holding what is
// searched of it.
#[given(expr = "the {word} page {string} titled {string} saying {string}")]
async fn the_page_titled_saying(
    world: &mut WebWorld,
    folder: String,
    name: String,
    title: String,
    text: String,
) {
    let root = scene_read(world)
        .folder
        .clone()
        .expect("This site reads the help as written.");
    let file = root.join(tag_of(&folder)).join(format!("{name}.json"));
    let parent = file.parent().expect("a page is in a folder");
    tokio::fs::create_dir_all(parent)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", parent.display()));
    let written = json!({ "title": title, "headings": [], "text": text });
    tokio::fs::write(&file, written.to_string())
        .await
        .unwrap_or_else(|failure| panic!("{} could not be written: {failure}", file.display()));
}

// Made when the first thing is asked of it, and not before, so that the pages the scenario writes
// are all written before the site reads them.
async fn site_of(world: &mut WebWorld) -> String {
    let scene = scene_of(world);
    if let Some(site) = &scene.site {
        return site.clone();
    }
    // Told no folder, the site searches the help the build wrote, as it is run.
    let Some(folder) = scene.folder.clone() else {
        let site = world.base_url.clone();
        scene_of(world).site = Some(site.clone());
        return site;
    };
    let told = folder.to_str().expect("a folder named in plain text");
    let site = site_told(&[("TEST_HELP_SEARCH_DIRECTORY", told)])
        .await
        .base_url;
    scene_of(world).site = Some(site.clone());
    world.base_url.clone_from(&site);
    site
}

// The readers ---------------------------------------------------------------------------------

#[given(expr = "a(n) {word} reader")]
async fn a_reader(world: &mut WebWorld, folder: String) {
    scene_of(world).tag = Some(tag_of(&folder));
}

#[given(expr = "an {word} reader who is not signed in")]
async fn a_reader_who_is_not_signed_in(world: &mut WebWorld, folder: String) {
    scene_of(world).tag = Some(tag_of(&folder));
}

#[given(expr = "an {word} reader who is signed in")]
async fn a_reader_who_is_signed_in(world: &mut WebWorld, folder: String) {
    let scene = scene_of(world);
    scene.tag = Some(tag_of(&folder));
    scene.signed_in = true;
}

// The questions -------------------------------------------------------------------------------

#[given(expr = "the reader's question {string}")]
async fn the_readers_question(world: &mut WebWorld, question: String) {
    scene_of(world).question = Some(question);
}

#[given(expr = "a question of {int} characters")]
async fn a_question_of_characters(world: &mut WebWorld, length: usize) {
    scene_of(world).question = Some("a".repeat(length));
}

#[given("a request that says nothing of a question")]
async fn a_request_that_says_nothing_of_a_question(world: &mut WebWorld) {
    scene_of(world).body = Some(json!({}));
}

// What a reader's browser sends, which holds the cookie of their session where they are signed
// in, and otherwise only the language it reads.
async fn headers_of(world: &WebWorld) -> Vec<(&'static str, String)> {
    let scene = scene_read(world);
    let mut headers = Vec::new();
    if let Some(tag) = &scene.tag {
        headers.push(("accept-language", tag.clone()));
    }
    if scene.signed_in {
        make_account(&AccountToMake {
            email_address: "reader@example.com".to_owned(),
            ..AccountToMake::default()
        })
        .await;
        let session = session_for("reader@example.com").await;
        headers.push(("cookie", format!("session={session}")));
    }
    headers
}

/// What the search answers, as far as the scenarios read it.
#[derive(Debug, Default, Deserialize)]
struct Said {
    results: Option<Vec<Found>>,
    error: Option<String>,
}

// A body of `None` is one never said, sent as JavaScript sends what is undefined: not at all.
async fn ask(world: &mut WebWorld, body: Option<&Value>) {
    let site = site_of(world).await;
    let mut request = client()
        .post(format!("{site}/api/site/help/search"))
        .header("content-type", "application/json");
    for (name, value) in headers_of(world).await {
        request = request.header(name, value);
    }
    if let Some(body) = body {
        request = request.body(body.to_string());
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The search was not answered: {failure}"));
    let status = answer.status().as_u16();
    // An answer that is not what the search says is read as saying nothing.
    let text = answer.text().await.unwrap_or_default();
    let said: Said = serde_json::from_str(&text).unwrap_or_default();
    let scene = scene_of(world);
    scene.status = Some(status);
    scene.error = said.error;
    if let Some(results) = said.results {
        scene.results = Some(results);
    }
}

fn question_put(world: &WebWorld) -> String {
    scene_read(world)
        .question
        .clone()
        .expect("No question was put.")
}

#[given("the question is asked")]
#[when("the question is asked")]
async fn the_question_is_asked(world: &mut WebWorld) {
    let question = question_put(world);
    ask(world, Some(&json!({ "query": question }))).await;
}

#[when("the request is sent")]
async fn the_request_is_sent(world: &mut WebWorld) {
    let body = scene_read(world).body.clone();
    ask(world, body.as_ref()).await;
}

// One more than the site allows, which is the limit it says it has.
#[when("the question is asked more often than is allowed")]
async fn the_question_is_asked_more_often_than_is_allowed(world: &mut WebWorld) {
    let question = question_put(world);
    for _ in 0..61 {
        ask(world, Some(&json!({ "query": question }))).await;
    }
}

#[when(expr = "the question is asked {int} times")]
async fn the_question_is_asked_times(world: &mut WebWorld, times: usize) {
    let question = question_put(world);
    for _ in 0..times {
        ask(world, Some(&json!({ "query": question }))).await;
    }
}

// What was found ------------------------------------------------------------------------------

fn result_at(world: &WebWorld, at: usize) -> Found {
    scene_read(world)
        .results
        .as_ref()
        .and_then(|results| results.get(at))
        .cloned()
        .unwrap_or_else(|| panic!("There is no result number {}.", at + 1))
}

#[then(expr = "the first result is {string}")]
async fn the_first_result_is(world: &mut WebWorld, title: String) {
    assert_eq!(result_at(world, 0).title, title);
}

#[then(expr = "the first result leads to the address {string}")]
async fn the_first_result_leads_to_the_address(world: &mut WebWorld, address: String) {
    assert_eq!(result_at(world, 0).url, Some(address));
}

#[then(expr = "the first result leads to the page {string}")]
async fn the_first_result_leads_to_the_page(world: &mut WebWorld, name: String) {
    assert_eq!(result_at(world, 0).url, Some(format!("/help/{name}")));
}

#[then("there are no results")]
async fn there_are_no_results(world: &mut WebWorld) {
    let results = scene_read(world)
        .results
        .as_ref()
        .expect("Nothing was searched for.");
    assert!(results.is_empty(), "{results:?}");
}

#[then(expr = "the question is refused with {string}")]
async fn the_question_is_refused_with(world: &mut WebWorld, code: String) {
    let scene = scene_read(world);
    assert_eq!(scene.status, Some(400));
    assert_eq!(scene.error, Some(code));
}

#[then("the next question is told to wait")]
async fn the_next_question_is_told_to_wait(world: &mut WebWorld) {
    assert_eq!(scene_read(world).status, Some(429));
}

// The panel -----------------------------------------------------------------------------------

const PANEL: &str = ".help-search";

async fn open_the_help(world: &mut WebWorld) {
    let site = site_of(world).await;
    if let Some(tag) = scene_read(world).tag.clone() {
        let host = url::Url::parse(&site)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .expect("the site's address");
        let cookie = Cookie::new("language", tag).domain(host).path("/");
        world
            .context()
            .add_cookies(&[cookie])
            .await
            .expect("the language kept");
    }
    world
        .page()
        .goto(&format!("{site}/help"), None)
        .await
        .unwrap_or_else(|failure| panic!("The help did not open: {failure}"));
}

#[when("the first page of the help is read")]
async fn the_first_page_of_the_help_is_read(world: &mut WebWorld) {
    open_the_help(world).await;
}

async fn title_of_the_panel(world: &WebWorld) -> String {
    world
        .page()
        .locator(format!("{PANEL} .help-search-title"))
        .inner_text()
        .await
        .expect("the panel's title")
        .trim()
        .to_owned()
}

#[then(expr = "the page has a panel called {string}")]
async fn the_page_has_a_panel_called(world: &mut WebWorld, name: String) {
    let panels = world
        .page()
        .locator(PANEL)
        .count()
        .await
        .expect("the panels counted");
    assert_eq!(panels, 1);
    assert_eq!(title_of_the_panel(world).await, name);
}

#[then(expr = "the panel is called {string}")]
async fn the_panel_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(title_of_the_panel(world).await, name);
}

#[then("the panel comes before the page's first heading")]
async fn the_panel_comes_before_the_pages_first_heading(world: &mut WebWorld) {
    // Where each is on the page, since the page is laid out top to bottom.
    let page = world.page();
    let panel_box = page
        .locator(PANEL)
        .bounding_box()
        .await
        .expect("where the panel is");
    let heading_box = page
        .locator("article.help h1, article.help h2")
        .first()
        .bounding_box()
        .await
        .expect("where the heading is");
    let before =
        matches!((panel_box, heading_box), (Some(panel), Some(heading)) if panel.y < heading.y);
    assert!(before, "The panel is not before the first heading.");
}

// Scripting is a property of a browser made, so the typing makes one that has it and opens the
// help again in it.
#[when(expr = "{string} is typed in the panel")]
async fn is_typed_in_the_panel(world: &mut WebWorld, typed: String) {
    with_scripting(world, None).await;
    open_the_help(world).await;
    world
        .page()
        .locator("#help-search-field")
        .fill(&typed, None)
        .await
        .expect("the question typed");
}

fn result_titled(world: &WebWorld, title: &str) -> playwright_rs::Locator {
    world
        .page()
        .locator(format!("{PANEL} .help-search-result-title"))
        .filter(FilterOptions::default().has_text(title))
}

async fn wait_for_the_result(world: &WebWorld, title: &str) {
    result_titled(world, title)
        .first()
        .wait_for(WaitForOptions::builder().timeout(5000.0).build())
        .await
        .unwrap_or_else(|failure| panic!("The panel showed no result {title}: {failure}"));
}

#[then(expr = "the panel shows the result {string}")]
async fn the_panel_shows_the_result(world: &mut WebWorld, title: String) {
    wait_for_the_result(world, &title).await;
    let shown = result_titled(world, &title)
        .count()
        .await
        .expect("the results counted");
    assert!(shown >= 1);
}

// Read from the result in the page, by its title, since a string handed to an element is not
// given it.
#[then(expr = "the words of the result {string} are black")]
async fn the_words_of_the_result_are_black(world: &mut WebWorld, title: String) {
    wait_for_the_result(world, &title).await;
    // The selector and the title reach the page as data and are never spliced into code.
    let read: Option<String> = evaluate_with(
        world.page(),
        r#"({ selector, title }) => { const result = [...document.querySelectorAll(selector)].find((each) => each.querySelector(".help-search-result-title")?.textContent === title); return result === undefined ? undefined : getComputedStyle(result.querySelector(".help-search-snippet")).color; }"#,
        &json!({ "selector": format!("{PANEL} .help-search-results li"), "title": title }),
    )
    .await;
    let read = read.unwrap_or_else(|| panic!("There is no result called {title}."));
    assert_eq!(read, "rgb(0, 0, 0)");
}

// Without scripting ---------------------------------------------------------------------------

/// The page the help answered a question asked as a form with.
struct FormAnswer(String);

/// Asks the help for `address` as a page without scripting asks, and answers its status and
/// what it said.
async fn asked_as_a_form(world: &mut WebWorld, address: &str) -> (u16, String) {
    let site = site_of(world).await;
    let mut request = client().get(format!("{site}{address}"));
    for (name, value) in headers_of(world).await {
        request = request.header(name, value);
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The help was not answered: {failure}"));
    let status = answer.status().as_u16();
    (status, answer.text().await.unwrap_or_default())
}

#[when(expr = "{string} is asked of the help as a form")]
async fn is_asked_of_the_help_as_a_form(world: &mut WebWorld, typed: String) {
    let (_, page) = asked_as_a_form(
        world,
        &format!("/help?question={}", encoded_component(&typed)),
    )
    .await;
    world.keep(FormAnswer(page));
}

/// A value written into an address as JavaScript's `encodeURIComponent` writes it, with a space
/// as `%20` rather than the `+` a form would send. It escapes a few marks that one leaves as they
/// are, such as `!` and `~`, which the site reads back the same.
fn encoded_component(value: &str) -> String {
    encoded(value).replace('+', "%20")
}

// Asked the way a page without scripting asks.
async fn ask_as_a_form(world: &mut WebWorld, address: &str, times: usize) {
    for _ in 0..times {
        let (status, _) = asked_as_a_form(world, address).await;
        scene_of(world).status = Some(status);
    }
}

#[when("the question is asked by the form more often than is allowed")]
async fn the_question_is_asked_by_the_form_more_often_than_is_allowed(world: &mut WebWorld) {
    let question = question_put(world);
    let address = format!("/help?question={}", encoded_component(&question));
    ask_as_a_form(world, &address, 61).await;
}

#[when(expr = "the question is asked by the form {int} times")]
async fn the_question_is_asked_by_the_form_times(world: &mut WebWorld, times: usize) {
    let question = question_put(world);
    let address = format!("/help?question={}", encoded_component(&question));
    ask_as_a_form(world, &address, times).await;
}

#[when("the help is opened more often than the questions are allowed")]
async fn the_help_is_opened_more_often_than_the_questions_are_allowed(world: &mut WebWorld) {
    ask_as_a_form(world, "/help", 61).await;
}

#[then("the next opening is not told to wait")]
async fn the_next_opening_is_not_told_to_wait(world: &mut WebWorld) {
    assert_eq!(scene_read(world).status, Some(200));
}

#[then(expr = "the page shows the result {string}")]
async fn the_page_shows_the_result(world: &mut WebWorld, title: String) {
    let FormAnswer(page) = world.kept::<FormAnswer>().expect("The help was not asked.");
    assert!(
        page.contains(&format!(
            r#"<span class="help-search-result-title">{title}</span>"#
        )),
        "The page does not show the result."
    );
}
