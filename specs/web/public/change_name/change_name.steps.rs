//! The change name page, in a real browser. The name is typed as a reader types it, and the
//! dialog submitted by its button. The TypeScript steps were
//! `specs/web/public/change-name/changeName.steps.ts`.
use cucumber::{given, then, when};
use url::Url;

use crate::support::languages::unmarked;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const CHANGE_NAME: &str = "/account/change-name";
const DIALOG: &str = "section.dialog";

async fn open(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{CHANGE_NAME}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The change name page would not open: {failure}"));
}

#[given("the change name page is open")]
async fn the_change_name_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the change name page is opened")]
async fn the_change_name_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

// Scripting is off unless a step asks for it back, so this is the same opening, said all the same
// because it is what the scenario is about.
#[when("the change name page is opened with scripting off")]
async fn the_change_name_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    open(world).await;
}

#[then("the change name page is shown")]
async fn the_change_name_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), CHANGE_NAME);
    let title = world
        .page()
        .locator(".dialog-title")
        .text_content()
        .await
        .expect("the title read")
        .unwrap_or_default();
    assert_eq!(unmarked(&title), words_for("changeName.title"));
}

#[given(expr = "the name {string} is typed")]
async fn the_name_is_typed(world: &mut WebWorld, name: String) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="name"]"#))
        .fill(&name, None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed: {failure}"));
}
