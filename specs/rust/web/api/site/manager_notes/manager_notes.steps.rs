//! What a manager asks of the website's own interface for a tournament's notes, and what they
//! change in them (`manager_notes.feature`). The TypeScript is
//! `specs/web/api/site/manager-notes/managerNotes.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, bare, told};
use crate::support::world::WebWorld;

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn notes_at(world: &WebWorld, tournament: &str) -> String {
    format!("/api/site/tournaments/{}/notes", bare(world, tournament))
}

fn note_part(world: &WebWorld, tournament: &str, title: &str) -> String {
    let id = world
        .notes
        .get(&within(tournament, title))
        .unwrap_or_else(|| panic!("No note called {title} in {tournament}."));
    part_of(id).to_owned()
}

// ---- The list

fn notes_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "notes")
}

fn note_listed(world: &WebWorld, title: &str) -> Value {
    notes_of(world)
        .into_iter()
        .find(|each| each["title"] == title)
        .unwrap_or_else(|| panic!("\"{title}\" is not listed."))
}

#[when(expr = "the notes of {string} are asked for")]
async fn the_notes_of_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = notes_at(world, &tournament);
    asked_as_caller(world, &path).await;
}

#[when("the notes of a tournament that is not there are asked for")]
async fn the_notes_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    asked_as_caller(world, &format!("/api/site/tournaments/{NOBODY}/notes")).await;
}

#[then(expr = "the notes listed hold {string}")]
async fn the_notes_listed_hold(world: &mut WebWorld, title: String) {
    note_listed(world, &title);
}

#[then(expr = "the notes listed do not hold {string}")]
async fn the_notes_listed_do_not_hold(world: &mut WebWorld, title: String) {
    assert!(
        !notes_of(world)
            .iter()
            .any(|each| each["title"] == title.as_str()),
        "\"{title}\" is listed."
    );
}

#[then(expr = "the notes listed hold {string} before {string}")]
async fn the_notes_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    let titles: Vec<String> = notes_of(world)
        .iter()
        .map(|each| each["title"].as_str().unwrap_or_default().to_owned())
        .collect();
    let one = titles.iter().position(|each| *each == first);
    let other = titles.iter().position(|each| *each == second);
    let (Some(one), Some(other)) = (one, other) else {
        panic!("Both are not listed: {}", titles.join(", "));
    };
    assert!(one < other, "\"{first}\" is not before \"{second}\".");
}

#[then(expr = "the note {string} listed is found at {string}")]
async fn the_note_listed_is_found_at(world: &mut WebWorld, title: String, slug: String) {
    assert_eq!(note_listed(world, &title)["slug"], Value::String(slug));
}

#[then("the notes listed say nothing of what the notes say")]
async fn the_notes_listed_say_nothing_of_what_the_notes_say(world: &mut WebWorld) {
    let notes = notes_of(world);
    assert!(
        notes.iter().all(|each| each.get("description").is_none()),
        "{notes:?}"
    );
}

// ---- One note

#[when(expr = "the note {string} of {string} is asked for")]
async fn the_note_of_is_asked_for(world: &mut WebWorld, title: String, tournament: String) {
    let path = format!(
        "{}/{}",
        notes_at(world, &tournament),
        note_part(world, &tournament, &title)
    );
    asked_as_caller(world, &path).await;
}

#[when(expr = "the note {string} of {string} is asked for in {string}")]
async fn the_note_of_is_asked_for_in(
    world: &mut WebWorld,
    title: String,
    owner: String,
    tournament: String,
) {
    let path = format!(
        "{}/{}",
        notes_at(world, &tournament),
        note_part(world, &owner, &title)
    );
    asked_as_caller(world, &path).await;
}

#[when(expr = "a note that is not there is asked for in {string}")]
async fn a_note_that_is_not_there_is_asked_for_in(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/{NOBODY}", notes_at(world, &tournament));
    asked_as_caller(world, &path).await;
}

#[when("a note of a tournament that is not there is asked for")]
async fn a_note_of_a_tournament_that_is_not_there_is_asked_for(world: &mut WebWorld) {
    asked_as_caller(
        world,
        &format!("/api/site/tournaments/{NOBODY}/notes/{NOBODY}"),
    )
    .await;
}

#[then(expr = "the note says its title is {string}")]
async fn the_note_says_its_title_is(world: &mut WebWorld, title: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("title"),
        Some(&Value::String(title)),
        "{}",
        answer.body
    );
}

#[then(expr = "the note says it says {string}")]
async fn the_note_says_it_says(world: &mut WebWorld, said: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("description"),
        Some(&Value::String(said)),
        "{}",
        answer.body
    );
}

#[then("the note says it says nothing")]
async fn the_note_says_it_says_nothing(world: &mut WebWorld) {
    let said = answered(world).field("description");
    assert!(
        matches!(said, None | Some(Value::Null)) || said == Some(&json!("")),
        "{said:?}"
    );
}

// ---- Editing

/// What the manager is about to change a note to, kept beside the world rather than on it, which
/// every scenario in `specs/rust/web` shares.
#[derive(Debug, Default)]
struct Edit {
    title: Option<String>,
    description: Option<String>,
}

#[given(expr = "the note is to be titled {string}")]
async fn the_note_is_to_be_titled(world: &mut WebWorld, title: String) {
    world.kept_mut::<Edit>().title = Some(title);
}

#[given(expr = "the note is to say {string}")]
async fn the_note_is_to_say(world: &mut WebWorld, said: String) {
    world.kept_mut::<Edit>().description = Some(said);
}

async fn edit(world: &mut WebWorld, tournament: &str, part: &str, title: &str) {
    let path = format!("{}/{part}", notes_at(world, tournament));
    let says = world.note_says.clone();
    let edit = world.kept_mut::<Edit>();
    let body = json!({
        "title": edit.title.as_deref().unwrap_or(title),
        "description": edit.description.as_deref().unwrap_or(&says),
    });
    told(world, Method::PUT, &path, Some(body)).await;
}

#[given(expr = "the note {string} of {string} is edited")]
#[when(expr = "the note {string} of {string} is edited")]
async fn the_note_of_is_edited(world: &mut WebWorld, title: String, tournament: String) {
    let part = note_part(world, &tournament, &title);
    edit(world, &tournament, &part, &title).await;
}

#[when(expr = "a note that is not there is edited in {string}")]
async fn a_note_that_is_not_there_is_edited_in(world: &mut WebWorld, tournament: String) {
    edit(world, &tournament, NOBODY, "Nothing").await;
}

// ---- Deleting

#[given(expr = "the note {string} of {string} is deleted")]
#[when(expr = "the note {string} of {string} is deleted")]
async fn the_note_of_is_deleted(world: &mut WebWorld, title: String, tournament: String) {
    let path = format!(
        "{}/{}",
        notes_at(world, &tournament),
        note_part(world, &tournament, &title)
    );
    told(world, Method::DELETE, &path, None).await;
}

#[when(expr = "a note that is not there is deleted in {string}")]
async fn a_note_that_is_not_there_is_deleted_in(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/{NOBODY}", notes_at(world, &tournament));
    told(world, Method::DELETE, &path, None).await;
}
