//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: what
//! it says.

use crate::admin_year_sport_slug_view_modal_dialogs_player_player::{
    all_marked, says_nothing_was_added, says_something, says_was_added,
};
use crate::support::browsing::matching::exactly;
use crate::support::browsing::page_reads::attribute_within;
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened};
use crate::support::on_pages::tournament_page::{eventually, tab_panel};
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::FilterOptions;

use super::OPEN;

#[given(expr = "a name of {int} characters is typed as the {string}")]
#[when(expr = "a name of {int} characters is typed as the {string}")]
async fn a_name_of_characters_is_typed_as_the(world: &mut WebWorld, count: usize, label: String) {
    field_of(world, &label)
        .fill(&"a".repeat(count), None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed: {failure}"));
}

#[then(expr = "the competition dialog says {string} was added")]
async fn the_competition_dialog_says_was_added(world: &mut WebWorld, name: String) {
    says_was_added(world, &name).await;
}

#[then("the competition dialog says nothing was added")]
async fn the_competition_dialog_says_nothing_was_added(world: &mut WebWorld) {
    says_nothing_was_added(world).await;
}

// A status is read out when what it says changes, without the reader being taken to it.
#[then("what the competition dialog says about what was added is announced")]
async fn what_the_competition_dialog_says_is_announced(world: &mut WebWorld) {
    says_something(world).await;
}

#[given("the way to add a competition is pressed")]
#[when("the way to add a competition is pressed")]
async fn the_way_to_add_a_competition_is_pressed(world: &mut WebWorld) {
    tab_panel(world)
        .locator("section > p button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to add a competition could not be pressed: {failure}")
        });
}

// Edit is the first a manager is offered on a competition, and is found by its place rather than
// its name, which is in the reader's language.
#[given(expr = "the way to edit the competition {string} is pressed")]
#[when(expr = "the way to edit the competition {string} is pressed")]
async fn the_way_to_edit_the_competition_is_pressed(world: &mut WebWorld, name: String) {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(&name))),
            ),
        )
        .locator(".listed-options button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to edit {name} could not be pressed: {failure}"));
}

#[given(expr = "{string} is typed into the competition's name")]
#[when(expr = "{string} is typed into the competition's name")]
async fn is_typed_into_the_competitions_name(world: &mut WebWorld, words: String) {
    dialog_of(world)
        .locator("#field-name")
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

#[then("every word in the competition dialog is in the test locale")]
async fn every_word_in_the_competition_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    opened(world).await;
    all_marked(world, OPEN, &[]).await;
}

// The competition's name is filled into what the dialog says, and read inside its marks with it.
#[then("every word in the competition dialog but the competition's name is in the test locale")]
async fn every_word_in_the_competition_dialog_but_the_competitions_name(world: &mut WebWorld) {
    says_something(world).await;
    all_marked(world, OPEN, &[]).await;
}

// What is said above the fields, about no one of them, by its code. The score dialog says it the
// same way, so the one step reads either.
#[then(regex = r#"^the (?:competition|score) dialog says "([^"]*)" above the fields$"#)]
async fn the_dialog_says_above_the_fields(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        let refused = attribute_within(
            &dialog_of(world).locator(".dialog-problems"),
            "data-refused",
            500.0,
        )
        .await?
        .unwrap_or_default();
        if refused.split(' ').any(|each| each == code) {
            Ok(())
        } else {
            Err(format!(
                "Above the fields says {}.",
                if refused.is_empty() {
                    "nothing"
                } else {
                    &refused
                }
            ))
        }
    })
    .await;
}
