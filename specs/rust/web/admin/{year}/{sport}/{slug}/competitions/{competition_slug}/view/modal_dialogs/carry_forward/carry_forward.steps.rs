//! The carry forward dialog (`carry_forward.feature`), open over a competition's Players tab. What
//! finds a field, types in it, presses a button and reads a modal dialog is shared with the
//! admin's other dialogs; these are what this one adds. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/competitions/{competition-slug}/view/modal-dialogs/
//! carry-forward/carry-forward.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    listed_item, refused_with,
};
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{eventually, settled};
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN)
}

async fn opened(world: &WebWorld) -> Locator {
    let dialog = dialog_of(world);
    dialog
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
    dialog
}

// Whatever the button is called in the reader's language.
#[given(expr = "the way to change the carry forward of the player {string} is pressed")]
#[when(expr = "the way to change the carry forward of the player {string} is pressed")]
async fn the_way_to_change_the_carry_forward_is_pressed(world: &mut WebWorld, name: String) {
    settled(world).await;
    listed_item(world, &name)
        .locator(r#"button[data-action="carryForward"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to change the carry forward of {name} could not be pressed: {failure}")
        });
}

// Found by where it is rather than by its label, which is in whatever language the page is in.
#[given(expr = "{string} is typed into the first count")]
#[when(expr = "{string} is typed into the first count")]
async fn is_typed_into_the_first_count(world: &mut WebWorld, words: String) {
    dialog_of(world)
        .locator("#field-matchWins")
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

#[then(expr = "the carry forward dialog names the player {string}")]
async fn the_carry_forward_dialog_names_the_player(world: &mut WebWorld, name: String) {
    let title = opened(world)
        .await
        .locator(".dialog-title")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's title could not be read: {failure}"));
    let title = title.trim();
    assert!(title.contains(&name), "It is titled {title}.");
}

// By the code it carries rather than the words, which are the reader's language's to choose.
#[then(expr = "the carry forward dialog says above its fields that it was refused with {string}")]
async fn the_carry_forward_dialog_says_it_was_refused_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        refused_with(
            &dialog_of(world).locator(".dialog-problems"),
            &code,
            "It says it was",
        )
        .await
    })
    .await;
}

// The player's name is filled into the title's words, and read inside its marks with them.
#[then("every word in the carry forward dialog but the player's name is in the test locale")]
async fn every_word_in_the_carry_forward_dialog_but_the_players_name(world: &mut WebWorld) {
    opened(world).await;
    let stray = unmarked_within(world, OPEN, &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}
