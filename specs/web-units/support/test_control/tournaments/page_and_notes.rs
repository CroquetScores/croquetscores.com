//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: the tournament's page, and its notes.

use super::super::{
    MANAGER, NOTES, NOTES_DELETED, NOTES_EDITED, TestControlSite, answered_with, controlled,
    the_tournament, the_tournaments_page, told_id,
};
use axum::http::StatusCode;
use cucumber::{given, then, when};
use serde_json::{Value, json};

// Not asserted, since what the page says is the scenario's own Then.
/// Asks for the tournament's own page, at the address the control told.
///
/// # Panics
///
/// As `the_tournaments_page` does: where no tournament was made, or no site was started.
#[when("the tournament's page is asked for")]
async fn the_tournaments_page_is_asked_for(world: &mut TestControlSite) {
    let answer = the_tournaments_page(world).await;
    world.asked = world.address.as_ref().map(|address| format!("/{address}"));
    world.answer = Some(answer);
}

/// Checks that the tournament's page says `words`.
///
/// # Panics
///
/// Where nothing was asked of the site, or the page does not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page says {string}")]
fn the_tournaments_page_says(world: &mut TestControlSite, words: String) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    assert!(page.contains(&words), "The page does not say {words}.");
}

/// Has the control add the note called `title` saying `description`, and keeps it.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the note's id in
/// JSON.
#[given(expr = "a note called {string} saying {string} is added through the control")]
async fn a_note_is_added(world: &mut TestControlSite, title: String, description: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "title": title,
        "description": description,
    });
    controlled(world, NOTES, body).await;
    answered_with(world, StatusCode::CREATED);
    world.note = Some(told_id(world));
}

/// Has the control edit the note to be called `title` saying `description`, and checks that it did.
///
/// # Panics
///
/// Where no note was added, no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the note is edited to be called {string} saying {string} through the control")]
async fn the_note_is_edited(world: &mut TestControlSite, title: String, description: String) {
    let mut body = the_note(world);
    body["title"] = Value::from(title);
    body["description"] = Value::from(description);
    controlled(world, NOTES_EDITED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to delete the note it added.
///
/// # Panics
///
/// Where no note was added, or no site was started.
#[when("the note is deleted through the control")]
async fn the_note_is_deleted(world: &mut TestControlSite) {
    let body = the_note(world);
    controlled(world, NOTES_DELETED, body).await;
}

/// The note the control added, named as editing or deleting it names it.
///
/// # Panics
///
/// Where the control added no note.
fn the_note(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "note": world.note.clone().expect("No note was added."),
    })
}
