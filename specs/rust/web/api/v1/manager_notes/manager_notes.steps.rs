//! A manager note added through the API (`manager_notes.feature`), asked as the website's page or an
//! app asks: a plain request, signed in by a session, a key or neither, as the scenario chose. The
//! TypeScript is `specs/web/api/v1/manager-notes/managerNotes.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::world::WebWorld;

fn notes_at(world: &WebWorld, tournament: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/notes", bare(world, tournament))
}

#[given(expr = "the note {string} is added to {string}")]
#[when(expr = "the note {string} is added to {string}")]
async fn the_note_is_added(world: &mut WebWorld, title: String, tournament: String) {
    let path = notes_at(world, &tournament, "/api/v1");
    let body = json!({ "title": title, "description": "" });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "the note {string} is added to {string} at the address it was at")]
async fn the_note_is_added_at_the_old_address(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let path = notes_at(world, &tournament, "/api/site");
    let body = json!({ "title": title, "description": "" });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "a note with a description of {int} accented letters is added to {string}")]
async fn a_long_note_is_added(world: &mut WebWorld, letters: usize, tournament: String) {
    let path = notes_at(world, &tournament, "/api/v1");
    let body = json!({ "title": "Long", "description": "é".repeat(letters) });
    told(world, Method::POST, &path, Some(body)).await;
}

// What the website's own page lists, which is how a manager sees them.
#[when(expr = "the notes of {string} are listed to the caller")]
async fn the_notes_are_listed(world: &mut WebWorld, tournament: String) {
    let path = notes_at(world, &tournament, "/api/site");
    listed_to_the_caller(world, &path, "The site would not list the notes.").await;
}

#[then("the API says the id of the note")]
async fn the_api_says_the_id_of_the_note(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("manager-notex/"), "{id}");
}

#[then(expr = "the site lists the note {string}")]
async fn the_site_lists_the_note(world: &mut WebWorld, title: String) {
    let notes = answered(world)
        .field("notes")
        .and_then(Value::as_array)
        .expect("The site listed no notes.");
    assert!(
        notes
            .iter()
            .any(|each| each.get("title") == Some(&json!(title))),
        "{title} is not listed."
    );
}
