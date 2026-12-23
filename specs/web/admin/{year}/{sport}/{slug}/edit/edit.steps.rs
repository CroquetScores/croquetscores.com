//! The edit page is the new tournament form begun as the tournament is, so the steps that read and
//! fill the form are the form's own (`new.steps.rs`). These are what changing a tournament adds:
//! opening it where the tournament is, the tournament being something the form should begin as, and
//! what is kept.
use cucumber::{given, then, when};
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use serde_json::{Map, Value, json};

use crate::support::already_there::tournaments::change_tournament;
use crate::support::locales::marks::unmarked_within;
use crate::support::running::kept::{kept_called, kept_of};
use crate::support::world::WebWorld;

// Opened at the tournament's address as it is now, which is where the reader is sent from the
// list.
async fn open_to_edit(world: &WebWorld, name: &str) {
    let tournament = kept_of(world, name).await;
    world
        .page()
        .goto(
            &format!("{}/admin/{}/edit", world.base_url, tournament.address),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page to edit {name} would not open: {failure}"));
}

#[given(expr = "the page to edit {string} is open")]
async fn the_page_to_edit_is_open(world: &mut WebWorld, name: String) {
    open_to_edit(world, &name).await;
}

#[when(expr = "the page to edit {string} is opened")]
async fn the_page_to_edit_is_opened(world: &mut WebWorld, name: String) {
    open_to_edit(world, &name).await;
}

// What a step changes, written as the object it is.
fn changed(changes: Value) -> Map<String, Value> {
    let Value::Object(changes) = changes else {
        panic!("what is changed written as an object");
    };
    changes
}

// What the tournament is before the page is opened. One that is national is not international,
// since the tournament refuses both (create.feature).

// In no region is the region left undefined, which is null here and left out of what the site is
// told (tournaments.rs).
#[given(expr = "the tournament {string} is in no region")]
async fn the_tournament_is_in_no_region(world: &mut WebWorld, name: String) {
    change_tournament(world, &name, &changed(json!({ "region": null }))).await;
}

// Only a tournament played by teams draws a level test, so the scenario says first that it is
// played by teams.
#[given(expr = "the tournament {string} draws a level test")]
async fn the_tournament_draws_a_level_test(world: &mut WebWorld, name: String) {
    change_tournament(world, &name, &changed(json!({ "levelTestsDrawn": true }))).await;
}

#[given(expr = "the tournament {string} has the subtitle {string}")]
async fn the_tournament_has_the_subtitle(world: &mut WebWorld, name: String, subtitle: String) {
    change_tournament(world, &name, &changed(json!({ "subtitle": subtitle }))).await;
}

#[then(expr = "the tournament {string} is kept with the subtitle {string}")]
async fn the_tournament_is_kept_with_the_subtitle(
    world: &mut WebWorld,
    name: String,
    subtitle: String,
) {
    assert_eq!(
        kept_called(world, &name).await.subtitle.as_deref(),
        Some(subtitle.as_str())
    );
}

#[then(expr = "the tournament {string} is kept drawing no level tests")]
async fn the_tournament_is_kept_drawing_no_level_tests(world: &mut WebWorld, name: String) {
    assert!(!kept_called(world, &name).await.level_tests_drawn);
}

// The subtitle is the manager's words, in a box of their own, and the regions are left as they
// were recorded (new.feature), so neither is read for marks. Once the form is drawn and its lists
// filled, which is once the country the tournament is in is chosen in its list.
#[then("every word in the form but the subtitle and the regions is in the test locale")]
async fn every_word_in_the_form_but_the_subtitle_and_the_regions(world: &mut WebWorld) {
    world
        .page()
        .locator("#field-region option:checked:not([value=''])")
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The form's lists were never filled: {failure}"));
    let stray = unmarked_within(world, "section.dialog", &["textarea", "#field-region"]).await;
    assert!(
        stray.is_empty(),
        "Words in the form came from elsewhere: {stray:?}"
    );
}
