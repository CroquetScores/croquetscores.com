//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: the managers' notes and the
//! commentaries.

use super::super::super::running::control::a_second_after_setting_up;
use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::json;

use super::{held, made, made_id, tournament_of, within};

// What the next manager note says, until the scenario says something else.
#[given(expr = "the manager note is to say {string}")]
async fn the_manager_note_is_to_say(world: &mut WebWorld, description: String) {
    world.note_says = description;
}

#[given(expr = "{string} has added the manager note {string} to {string}")]
async fn has_added_the_manager_note_to(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "title": title,
        "description": world.note_says,
    });
    let id = made_id("add the note", "/tournaments/notes", body).await;
    world.notes.insert(within(&tournament, &title), id);
}

fn note_in(world: &WebWorld, tournament: &str, title: &str) -> String {
    held(
        &world.notes,
        &within(tournament, title),
        &format!("note called {title} in {tournament}"),
    )
}

#[given(expr = "{string} has edited the manager note {string} of {string} to {string}")]
async fn has_edited_the_manager_note_of_to(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
    to: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "note": note_in(world, &tournament, &title),
        "title": to,
        "description": world.note_says,
    });
    made("edit the note", "/tournaments/notes/edit", body).await;
    let note = note_in(world, &tournament, &title);
    world.notes.insert(within(&tournament, &to), note);
}

#[given(expr = "{string} has deleted the manager note {string} of {string}")]
async fn has_deleted_the_manager_note_of(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "note": note_in(world, &tournament, &title),
    });
    made("delete the note", "/tournaments/notes/delete", body).await;
}

// The commentaries and comments a scenario says are there, known by their titles and their
// words.
#[given(expr = "{string} has started the commentary {string} on {string}")]
async fn has_started_the_commentary_on(
    world: &mut WebWorld,
    account: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "title": title,
    });
    let id = made_id("start the commentary", "/tournaments/commentaries", body).await;
    world.commentaries.insert(within(&tournament, &title), id);
}

fn commentary_in(world: &WebWorld, tournament: &str, title: &str) -> String {
    held(
        &world.commentaries,
        &within(tournament, title),
        &format!("commentary called {title} in {tournament}"),
    )
}

// A scenario cannot write a line break inside a step's quotes, so it writes "\\n", which is sent
// as the line break it stands for.
fn lines(text: &str) -> String {
    text.replace("\\n", "\n")
}

#[given(expr = "{string} has added the comment {string} to {string} of {string}")]
async fn has_added_the_comment_to_of(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "text": lines(&text),
    });
    let id = made_id("add the comment", "/commentaries/comments", body).await;
    world
        .comments
        .insert(within(&within(&tournament, &title), &text), id);
}

fn comment_in(world: &WebWorld, tournament: &str, title: &str, text: &str) -> String {
    held(
        &world.comments,
        &within(&within(tournament, title), text),
        &format!("comment {text} in {title} of {tournament}"),
    )
}

#[given(expr = "{string} has edited the comment {string} in {string} of {string} to {string}")]
async fn has_edited_the_comment_in_of_to(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
    to: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "comment": comment_in(world, &tournament, &title, &text),
        "text": lines(&to),
        "at": a_second_after_setting_up(),
    });
    made("edit the comment", "/commentaries/comments/edit", body).await;
    let comment = comment_in(world, &tournament, &title, &text);
    world
        .comments
        .insert(within(&within(&tournament, &title), &to), comment);
}

#[given(expr = "{string} has deleted the comment {string} in {string} of {string}")]
async fn has_deleted_the_comment_in_of(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "comment": comment_in(world, &tournament, &title, &text),
    });
    made("delete the comment", "/commentaries/comments/delete", body).await;
}
