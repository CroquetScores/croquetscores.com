//! A tournament's manager notes through the API (`manager_notes.feature`), asked as the website's
//! page or an app asks: a plain request, signed in by a session, a key or neither, as the scenario
//! chose. What each asked at the address it was at, under `/api/site`, is asked as the page asked it
//! there, so that a scenario can see it is no longer answered.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::list_of;
use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::browsing::ids::part_of;
use crate::support::world::WebWorld;

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

const API: &str = "/api/v1";

// Where the notes were before they were moved to the API.
const WAS: &str = "/api/site";

fn notes_at(world: &WebWorld, tournament: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/notes", bare(world, tournament))
}

fn note_part(world: &WebWorld, tournament: &str, title: &str) -> String {
    let id = world
        .notes
        .get(&within(tournament, title))
        .unwrap_or_else(|| panic!("No note called {title} in {tournament}."));
    part_of(id).to_owned()
}

fn note_at(world: &WebWorld, tournament: &str, title: &str, api: &str) -> String {
    format!(
        "{}/{}",
        notes_at(world, tournament, api),
        note_part(world, tournament, title)
    )
}

// ---- Adding

#[given(expr = "the note {string} is added to {string}")]
#[when(expr = "the note {string} is added to {string}")]
async fn the_note_is_added(world: &mut WebWorld, title: String, tournament: String) {
    let path = notes_at(world, &tournament, API);
    let body = json!({ "title": title, "description": "" });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "the note {string} is added to {string} at the address it was at")]
async fn the_note_is_added_at_the_old_address(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let path = notes_at(world, &tournament, WAS);
    let body = json!({ "title": title, "description": "" });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "a note with a description of {int} accented letters is added to {string}")]
async fn a_long_note_is_added(world: &mut WebWorld, letters: usize, tournament: String) {
    let path = notes_at(world, &tournament, API);
    let body = json!({ "title": "Long", "description": "é".repeat(letters) });
    told(world, Method::POST, &path, Some(body)).await;
}

#[then("the API says the id of the note")]
async fn the_api_says_the_id_of_the_note(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("manager-note/"), "{id}");
}

// What the website's own page lists, which is how a manager sees them, and which fails the step
// where they are not listed rather than leaving that to the next.
#[when(expr = "the notes of {string} are listed to the caller")]
async fn the_notes_are_listed(world: &mut WebWorld, tournament: String) {
    let path = notes_at(world, &tournament, API);
    listed_to_the_caller(world, &path, "The site would not list the notes.").await;
}

#[then(expr = "the site lists the note {string}")]
async fn the_site_lists_the_note(world: &mut WebWorld, title: String) {
    note_listed(world, &title);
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
    let path = notes_at(world, &tournament, API);
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "the notes of {string} are asked for at the address they were at")]
async fn the_notes_of_are_asked_for_at_the_old_address(world: &mut WebWorld, tournament: String) {
    let path = notes_at(world, &tournament, WAS);
    told(world, Method::GET, &path, None).await;
}

#[when("the notes of a tournament that is not there are asked for")]
async fn the_notes_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    told(
        world,
        Method::GET,
        &format!("{API}/tournaments/{NOBODY}/notes"),
        None,
    )
    .await;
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
    let path = note_at(world, &tournament, &title, API);
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "the note {string} of {string} is asked for at the address it was at")]
async fn the_note_of_is_asked_for_at_the_old_address(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let path = note_at(world, &tournament, &title, WAS);
    told(world, Method::GET, &path, None).await;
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
        notes_at(world, &tournament, API),
        note_part(world, &owner, &title)
    );
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "a note that is not there is asked for in {string}")]
async fn a_note_that_is_not_there_is_asked_for_in(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/{NOBODY}", notes_at(world, &tournament, API));
    told(world, Method::GET, &path, None).await;
}

#[when("a note of a tournament that is not there is asked for")]
async fn a_note_of_a_tournament_that_is_not_there_is_asked_for(world: &mut WebWorld) {
    let path = format!("{API}/tournaments/{NOBODY}/notes/{NOBODY}");
    told(world, Method::GET, &path, None).await;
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
/// every scenario in `specs/web` shares.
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

// The note's title and what it says, said again together, each as the scenario changed it or as
// the note was added.
fn edited(world: &mut WebWorld, title: &str) -> Value {
    let says = world.note_says.clone();
    let edit = world.kept_mut::<Edit>();
    json!({
        "title": edit.title.as_deref().unwrap_or(title),
        "description": edit.description.as_deref().unwrap_or(&says),
    })
}

#[given(expr = "the note {string} of {string} is edited")]
#[when(expr = "the note {string} of {string} is edited")]
async fn the_note_of_is_edited(world: &mut WebWorld, title: String, tournament: String) {
    let path = format!("{}/edit", note_at(world, &tournament, &title, API));
    let body = edited(world, &title);
    told(world, Method::POST, &path, Some(body)).await;
}

// As the website's page edited it there, saying the note again in whole.
#[given(expr = "the note {string} of {string} is edited at the address it was at")]
async fn the_note_of_is_edited_at_the_old_address(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let path = note_at(world, &tournament, &title, WAS);
    let body = edited(world, &title);
    told(world, Method::PUT, &path, Some(body)).await;
}

#[when(expr = "a note that is not there is edited in {string}")]
async fn a_note_that_is_not_there_is_edited_in(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/{NOBODY}/edit", notes_at(world, &tournament, API));
    let body = edited(world, "Nothing");
    told(world, Method::POST, &path, Some(body)).await;
}

// ---- Deleting

#[given(expr = "the note {string} of {string} is deleted")]
#[when(expr = "the note {string} of {string} is deleted")]
async fn the_note_of_is_deleted(world: &mut WebWorld, title: String, tournament: String) {
    let path = format!("{}/delete", note_at(world, &tournament, &title, API));
    told(world, Method::POST, &path, None).await;
}

// As the website's page deleted it there.
#[given(expr = "the note {string} of {string} is deleted at the address it was at")]
async fn the_note_of_is_deleted_at_the_old_address(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let path = note_at(world, &tournament, &title, WAS);
    told(world, Method::DELETE, &path, None).await;
}

#[when(expr = "a note that is not there is deleted in {string}")]
async fn a_note_that_is_not_there_is_deleted_in(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/{NOBODY}/delete", notes_at(world, &tournament, API));
    told(world, Method::POST, &path, None).await;
}
