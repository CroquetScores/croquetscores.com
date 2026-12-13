//! The add players dialog (`add_players.feature`), open over a competition's Players tab. What
//! opens a question, confirms it and declines it is shared with the tab's own questions
//! (`competition_players_tab.steps.rs`); these are what this dialog adds. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/competitions/{competition-slug}/view/modal-dialogs/
//! add-players/add-players.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::admin_home_tournaments::answer_to;
use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    read, refused_with,
};
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::tournament_page::{eventually, settled, tab_panel};
use crate::support::world::WebWorld;

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator("dialog[open]")
}

async fn opened(world: &WebWorld) -> Locator {
    let dialog = dialog_of(world);
    dialog
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
    dialog
}

fn add_several(world: &WebWorld) -> Locator {
    tab_panel(world).locator(r#"button[data-action="addSeveral"]"#)
}

// Whatever the button is called in the reader's language, by what it does.
#[given("the way to add several players is pressed")]
#[when("the way to add several players is pressed")]
async fn the_way_to_add_several_players_is_pressed(world: &mut WebWorld) {
    settled(world).await;
    add_several(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to add several players could not be pressed: {failure}")
        });
}

#[then("the way to add several players is offered")]
async fn the_way_to_add_several_players_is_offered(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match read(add_several(world).count().await, "It could not be counted")? {
            1 => Ok(()),
            count => Err(format!("It is offered {count} times.")),
        }
    })
    .await;
}

#[then("the way to add several players is not offered")]
async fn the_way_to_add_several_players_is_not_offered(world: &mut WebWorld) {
    settled(world).await;
    let world = &*world;
    eventually(world, || async {
        match read(add_several(world).count().await, "It could not be counted")? {
            0 => Ok(()),
            count => Err(format!("It is offered {count} times.")),
        }
    })
    .await;
}

#[then("the add players dialog is open")]
async fn the_add_players_dialog_is_open(world: &mut WebWorld) {
    let dialog = opened(world).await;
    assert_eq!(
        dialog
            .locator(".add-players-offered")
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}")),
        1,
        "The dialog open is not the add players dialog."
    );
}

#[then("the add players dialog is closed")]
async fn the_add_players_dialog_is_closed(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match read(dialog_of(world).count().await, "It could not be counted")? {
            0 => Ok(()),
            _ => Err("A modal dialog is open.".to_owned()),
        }
    })
    .await;
}

#[then(expr = "the add players dialog is titled {string}")]
async fn the_add_players_dialog_is_titled(world: &mut WebWorld, title: String) {
    let found = opened(world)
        .await
        .locator(".dialog-title")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's title could not be read: {failure}"));
    assert_eq!(found.trim(), title);
}

#[then(expr = "the add players dialog's first button is {string}")]
async fn the_add_players_dialogs_first_button_is(world: &mut WebWorld, words: String) {
    let found = opened(world)
        .await
        .locator(".dialog-buttons button")
        .first()
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be read: {failure}"));
    assert_eq!(found.trim(), words);
}

async fn offered(world: &WebWorld) -> Vec<String> {
    opened(world)
        .await
        .locator(".add-players-offered label")
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The players offered could not be read: {failure}"))
        .iter()
        .map(|name| name.trim().to_owned())
        .collect()
}

#[then(expr = "the add players dialog offers {string}")]
async fn the_add_players_dialog_offers(world: &mut WebWorld, name: String) {
    let offered = offered(world).await;
    assert!(offered.contains(&name), "It offers {offered:?}.");
}

#[then(expr = "the add players dialog does not offer {string}")]
async fn the_add_players_dialog_does_not_offer(world: &mut WebWorld, name: String) {
    let offered = offered(world).await;
    assert!(!offered.contains(&name), "It offers {offered:?}.");
}

#[then(expr = "the first player the add players dialog offers is {string}")]
async fn the_first_player_the_add_players_dialog_offers_is(world: &mut WebWorld, name: String) {
    let offered = offered(world).await;
    assert_eq!(offered.first(), Some(&name), "It offers {offered:?}.");
}

// The name read as a pattern, as the TypeScript reads it, and not escaped.
fn box_of(world: &WebWorld, name: &str) -> Locator {
    dialog_of(world)
        .locator(".add-players-offered label")
        .locator(format!(
            "internal:has-text={}",
            pattern_in_selector(&format!(r"^\s*{name}\s*$"))
        ))
        .locator("input")
}

#[given(expr = "{string} is ticked in the add players dialog")]
async fn is_ticked_in_the_add_players_dialog(world: &mut WebWorld, name: String) {
    box_of(world, &name)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be ticked: {failure}"));
}

#[given("every player is ticked in the add players dialog")]
async fn every_player_is_ticked_in_the_add_players_dialog(world: &mut WebWorld) {
    dialog_of(world)
        .locator(r#"input[data-select="all"]"#)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("Every player could not be ticked: {failure}"));
}

#[then(expr = "{string} is still ticked in the add players dialog")]
async fn is_still_ticked_in_the_add_players_dialog(world: &mut WebWorld, name: String) {
    opened(world).await;
    assert!(
        box_of(world, &name)
            .is_checked()
            .await
            .unwrap_or_else(|failure| panic!("{name} could not be read: {failure}")),
        "{name} is not ticked."
    );
}

async fn first_button_pressed(world: &WebWorld) {
    dialog_of(world)
        .locator(".dialog-buttons button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The dialog's first button could not be pressed: {failure}")
        });
}

// The first button, which does what the dialog is for, whatever it is called. Waited for until the
// site has answered, since the competition is read straight after and the answer is what says it
// has been entered.
async fn pressed_and_answered(world: &WebWorld) {
    let answered = answer_to(world.page(), |path, method| {
        path.ends_with("/players/many") && method == "POST"
    })
    .await;
    first_button_pressed(world).await;
    answered.status().await;
    settled(world).await;
}

#[given("Add Selected is pressed")]
#[when("Add Selected is pressed")]
async fn add_selected_is_pressed(world: &mut WebWorld) {
    pressed_and_answered(world).await;
}

#[when("Add the Rest is pressed")]
async fn add_the_rest_is_pressed(world: &mut WebWorld) {
    pressed_and_answered(world).await;
}

// Nothing is sent, so there is no answer to wait for.
#[when("Add Selected is pressed with nobody ticked")]
async fn add_selected_is_pressed_with_nobody_ticked(world: &mut WebWorld) {
    first_button_pressed(world).await;
    settled(world).await;
}

// The second dialog, which replaces the first.
#[then("the question of the players who cannot be added is open")]
async fn the_question_of_the_players_who_cannot_be_added_is_open(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match read(
            dialog_of(world)
                .locator(".add-players-not-entered")
                .count()
                .await,
            "It could not be counted",
        )? {
            1 => Ok(()),
            _ => Err("The question is not open.".to_owned()),
        }
    })
    .await;
}

fn not_entered(world: &WebWorld) -> Locator {
    dialog_of(world).locator(".add-players-not-entered li")
}

#[then(expr = "the question does not name {string}")]
async fn the_question_does_not_name(world: &mut WebWorld, name: String) {
    opened(world).await;
    let said = not_entered(world)
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The question could not be read: {failure}"))
        .join(" ");
    assert!(!said.contains(&name), "It says {said:?}.");
}

// By the code it carries rather than the words, which are the reader's language's to choose.
#[then(expr = "the question says {string} was refused with {string}")]
async fn the_question_says_was_refused_with(world: &mut WebWorld, name: String, code: String) {
    opened(world).await;
    let row = not_entered(world).filter(FilterOptions::default().has_text(&name));
    assert_eq!(
        row.get_attribute("data-refused")
            .await
            .unwrap_or_else(|failure| panic!("The question could not be read: {failure}")),
        Some(code)
    );
}

#[then(expr = "the add players dialog says above its list that it was refused with {string}")]
async fn the_add_players_dialog_says_it_was_refused_with(world: &mut WebWorld, code: String) {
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
