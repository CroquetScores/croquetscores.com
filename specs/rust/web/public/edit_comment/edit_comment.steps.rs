//! A comment's own page, where the commentary's writer edits it or deletes it, in a real browser.
//! What is typed into its box, and sent, is the commentary page's (`commentary.steps.rs`). The
//! TypeScript steps are `specs/web/public/edit-comment/editComment.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, Locator};
use regex::Regex;
use url::Url;

use crate::support::browser::with_scripting;
use crate::support::http::client;
use crate::support::languages::unmarked;
use crate::support::world::WebWorld;

// Where the page that edits the comment that said `text` is: the commentary's address followed by
// "comments", the comment id's own characters and "edit". The commentary's address is found by
// pressing its title on the tournament's list of commentaries, since what a title is made into is
// the site's to say.
async fn edit_path_of(world: &WebWorld, text: &str) -> String {
    let ending = format!("\u{0}{text}");
    let (key, id) = world
        .comments
        .iter()
        .find(|(each, _)| each.ends_with(&ending))
        .unwrap_or_else(|| panic!("No comment said {text}."));
    let mut parts = key.split('\u{0}');
    let name = parts.next().unwrap_or_default();
    let title = parts.next().unwrap_or_default();
    let tournament = world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name}."));
    // Asked for by itself and read as text, so that the reader's own page is not taken elsewhere
    // by asking.
    let mut request = client().get(format!(
        "{}/{}/commentaries",
        world.base_url, tournament.address
    ));
    for (header, value) in &world.extra_headers {
        request = request.header(header, value);
    }
    let list = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The commentaries were not answered: {failure}"))
        .text()
        .await
        .expect("the commentaries read");
    let href =
        Regex::new(r#"<a href="([^"]*)"><span class="commentary-listed-title">([^<]*)</span>"#)
            .expect("the pattern")
            .captures_iter(&list)
            .find(|found| &found[2] == title)
            .map_or_else(
                || panic!("No commentary is called {title}."),
                |found| found[1].to_owned(),
            );
    let own = id.find('/').map_or(id.as_str(), |at| &id[at + 1..]);
    format!("{href}/comments/{own}/edit")
}

async fn goto(world: &WebWorld, path: &str) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

async fn open(world: &WebWorld, text: &str) {
    let path = edit_path_of(world, text).await;
    goto(world, &path).await;
}

// The page that asks before deleting it, beside the page that edits it.
async fn open_to_delete(world: &WebWorld, text: &str) {
    let edit = edit_path_of(world, text).await;
    let path = edit
        .strip_suffix("/edit")
        .map_or_else(|| edit.clone(), |before| format!("{before}/delete"));
    goto(world, &path).await;
}

#[given(expr = "the page to delete the comment {string} is open")]
async fn the_page_to_delete_the_comment_is_open(world: &mut WebWorld, text: String) {
    open_to_delete(world, &text).await;
}

#[when(expr = "the page to delete the comment {string} is opened")]
async fn the_page_to_delete_the_comment_is_opened(world: &mut WebWorld, text: String) {
    open_to_delete(world, &text).await;
}

#[given(expr = "the page to edit the comment {string} is open with scripting on")]
async fn the_page_to_edit_the_comment_is_open_with_scripting_on(
    world: &mut WebWorld,
    text: String,
) {
    with_scripting(world, None).await;
    open(world, &text).await;
}

#[given(expr = "the page to edit the comment {string} is open")]
async fn the_page_to_edit_the_comment_is_open(world: &mut WebWorld, text: String) {
    open(world, &text).await;
}

#[when(expr = "the page to edit the comment {string} is opened")]
async fn the_page_to_edit_the_comment_is_opened(world: &mut WebWorld, text: String) {
    open(world, &text).await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[given(expr = "the page to edit the comment {string} is open with scripting off")]
async fn the_page_to_edit_the_comment_is_open_with_scripting_off(
    world: &mut WebWorld,
    text: String,
) {
    open(world, &text).await;
}

#[then(expr = "the page to edit the comment {string} is shown")]
async fn the_page_to_edit_the_comment_is_shown(world: &mut WebWorld, text: String) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), edit_path_of(world, &text).await);
    let boxed = world
        .page()
        .locator("main .comment-box")
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The comment's box could not be read: {failure}"));
    assert_eq!(boxed, text);
}

fn button_called(world: &WebWorld, name: &str) -> Locator {
    world.page().locator("main").get_by_role(
        AriaRole::Button,
        Some(GetByRoleOptions::default().name(name).exact(true)),
    )
}

#[then(regex = r#"^the page (offers|does not offer) the button "(.*)"$"#)]
async fn the_page_offers_the_button(world: &mut WebWorld, offers: String, name: String) {
    let found = button_called(world, &name)
        .count()
        .await
        .expect("the buttons counted");
    assert_eq!(found, usize::from(offers == "offers"));
}

async fn said_in(page: &Locator, selector: &str) -> String {
    unmarked(
        &page
            .locator(selector)
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("{selector} could not be read: {failure}"))
            .unwrap_or_default(),
    )
    .trim()
    .to_owned()
}

#[then(expr = "the page asks whether to delete the comment {string}")]
async fn the_page_asks_whether_to_delete_the_comment(world: &mut WebWorld, text: String) {
    let page = world.page().locator("main");
    assert_eq!(
        said_in(&page, ".delete-question").await,
        "Delete this comment? It cannot be undone."
    );
    assert_eq!(said_in(&page, ".delete-comment").await, text);
}

async fn press_and_wait(world: &WebWorld, selector: &str) {
    world
        .page()
        .locator(selector)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("the delete is confirmed")]
async fn the_delete_is_confirmed(world: &mut WebWorld) {
    press_and_wait(world, "main .delete-form button").await;
}

#[when("the delete is called off")]
async fn the_delete_is_called_off(world: &mut WebWorld) {
    press_and_wait(world, "main .delete-keep a").await;
}
