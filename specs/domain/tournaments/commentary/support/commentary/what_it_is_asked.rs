//! The steps of `commentary.feature`, in `tournaments/commentary/commentary.steps.rs`: what it is
//! asked.

use croquetscores_domain::tournaments::commentary::CommentId;
use cucumber::when;
use std::str::FromStr;

use super::the_stream::id_of_the_comment_saying;
use super::{Commentaries, text_from, title_from};

/// Starts the commentary called `title`, keeping what refuses it.
///
/// # Panics
///
/// Where the scenario named no account; or as `started` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the commentary {string} is started")]
fn the_commentary_is_started(world: &mut Commentaries, title: String) {
    let by = world.scenario.by();
    let made = world.started(&title, &by);
    world.scenario.keep(made);
}

/// Changes the commentary's title to `title`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on making the title or changing it, which
/// `CommentaryTitle::new` and `Commentary::change_title` say never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the commentary's title is changed to {string}")]
fn the_commentarys_title_is_changed_to(world: &mut Commentaries, title: String) {
    let others = &world.taken.titles;
    world.scenario.ask(|commentary, by, at| {
        let title = title_from(&title)?;
        commentary
            .change_title(&title, others, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Adds the comment `text`, as the id the scenario named or a new one.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on adding the comment, which `Commentary::add_comment` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is added")]
fn the_comment_is_added(world: &mut Commentaries, text: String) {
    let id = world.comment_id.take().unwrap_or_else(CommentId::mint);
    world.scenario.ask(|commentary, by, at| {
        let text = text_from(&text)?;
        commentary
            .add_comment(&id, &text, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Edits the comment `id` to say `edited`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on editing the comment, which `Commentary::edit_comment` says
/// never happens in practice.
pub(super) fn edit(world: &mut Commentaries, id: &CommentId, edited: &str) {
    world.scenario.ask(|commentary, by, at| {
        let edited = text_from(edited)?;
        commentary
            .edit_comment(id, &edited, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Edits the comment `text` to say `edited`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, as `id_of_the_comment_saying` says; or as
/// `edit` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is edited to {string}")]
fn the_comment_is_edited_to(world: &mut Commentaries, text: String, edited: String) {
    let id = id_of_the_comment_saying(world, &text);
    edit(world, &id, &edited);
}

/// Edits the comment known by `id` to say `edited`.
///
/// # Panics
///
/// Where `id` is not a comment's id; or as `edit` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment known by {string} is edited to {string}")]
fn the_comment_known_by_is_edited_to(world: &mut Commentaries, id: String, edited: String) {
    let id = CommentId::from_str(&id).expect("a comment id");
    edit(world, &id, &edited);
}

/// Deletes the comment `id`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on deleting the comment, which `Commentary::delete_comment`
/// says never happens in practice.
pub(super) fn delete(world: &mut Commentaries, id: &CommentId) {
    world.scenario.ask(|commentary, by, at| {
        commentary
            .delete_comment(id, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Deletes the comment `text`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, as `id_of_the_comment_saying` says; or as
/// `delete` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is deleted")]
fn the_comment_is_deleted(world: &mut Commentaries, text: String) {
    let id = id_of_the_comment_saying(world, &text);
    delete(world, &id);
}

/// Deletes the comment known by `id`.
///
/// # Panics
///
/// Where `id` is not a comment's id; or as `delete` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment known by {string} is deleted")]
fn the_comment_known_by_is_deleted(world: &mut Commentaries, id: String) {
    let id = CommentId::from_str(&id).expect("a comment id");
    delete(world, &id);
}
