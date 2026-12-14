//! The page that starts a commentary, in a real browser. The title is typed as a reader types it,
//! and the dialog submitted by its button. The TypeScript steps were
//! `specs/web/public/start-commentary/startCommentary.steps.ts`.
use cucumber::{given, then};

use crate::support::world::WebWorld;

const DIALOG: &str = "section.dialog";

#[then("the dialog asks for a title")]
async fn the_dialog_asks_for_a_title(world: &mut WebWorld) {
    let input = world.page().locator(DIALOG).get_by_label("Title", true);
    let count = input
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The fields could not be counted: {failure}"));
    assert_eq!(count, 1, "The dialog has no field for a title.");
    let kind = input
        .get_attribute("type")
        .await
        .unwrap_or_else(|failure| panic!("The field could not be read: {failure}"));
    assert_eq!(kind.as_deref(), Some("text"));
}

async fn type_title(world: &WebWorld, title: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="title"]"#))
        .fill(title, None)
        .await
        .unwrap_or_else(|failure| panic!("The title could not be typed: {failure}"));
}

#[given(expr = "the title {string} is typed")]
async fn the_title_is_typed(world: &mut WebWorld, title: String) {
    type_title(world, &title).await;
}

#[given(expr = "a title of {int} characters is typed")]
async fn a_title_of_characters_is_typed(world: &mut WebWorld, length: usize) {
    type_title(world, &"a".repeat(length)).await;
}

#[given(expr = "a title of {int} characters with spaces around it is typed")]
async fn a_title_of_characters_with_spaces_around_it_is_typed(world: &mut WebWorld, length: usize) {
    type_title(world, &format!("  {}  ", "a".repeat(length))).await;
}

#[then(expr = "the tournament {string} has a commentary with a title of {int} characters")]
async fn the_tournament_has_a_commentary_with_a_title_of_characters(
    world: &mut WebWorld,
    name: String,
    length: usize,
) {
    let address = world.tournaments.get(&name).map_or_else(
        || panic!("No tournament called {name} was created."),
        |made| made.address.clone(),
    );
    let page = world.page();
    page.goto(&format!("{}/{address}/commentaries", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The commentaries would not open: {failure}"));
    let titles = page
        .locator("main .commentary-listed-title")
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The titles could not be read: {failure}"));
    let wanted = "a".repeat(length);
    assert!(
        titles.iter().any(|each| each.trim() == wanted),
        "It has {titles:?}."
    );
}
