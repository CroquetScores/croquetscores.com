//! The steps of `commentary.feature`, in `tournaments/commentary/commentary.steps.rs`: the stream:
//! the commentary started, and its comments.

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{CommentaryCommentAdded, CommentaryCommentEdited, Event};
use croquetscores_domain::tournaments::commentary::CommentId;
use cucumber::given;
use std::str::FromStr;

use super::{Commentaries, text_from, title_from};

/// Keeps in the stream the commentary called `title` being started.
///
/// # Panics
///
/// Where the scenario named no account, or starting the commentary is refused; or as `started`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where the commentary {string} was started")]
fn a_stream_where_the_commentary_was_started(world: &mut Commentaries, title: String) {
    let by = world.scenario.by();
    let mut commentary = world
        .started(&title, &by)
        .expect("a commentary that can be started");
    world.scenario.stream.extend(commentary.hand_over());
}

/// Keeps in the stream a commentary called Day one being started by `written`.
///
/// # Panics
///
/// Where `written` is not an account's id, or starting the commentary is refused; or as `started`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where a commentary was started by {string}")]
fn a_stream_where_a_commentary_was_started_by(world: &mut Commentaries, written: String) {
    let by = AccountId::from_str(&written).expect("an account");
    let mut commentary = world
        .started("Day one", &by)
        .expect("a commentary that can be started");
    world.scenario.stream.extend(commentary.hand_over());
}

/// Keeps in the stream the commentary's title being changed to `title`.
///
/// # Panics
///
/// Where `title` cannot be a commentary's title, or changing the title is refused; or as
/// `title_from` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary's title was changed to {string}")]
fn the_commentarys_title_was_changed_to(world: &mut Commentaries, title: String) {
    let title = title_from(&title).expect("a title");
    world.scenario.happened(|commentary, by, at| {
        commentary
            .change_title(&title, &[], by, at)
            .expect("a change of title");
    });
}

/// Keeps in the stream the comment `text` being added.
///
/// # Panics
///
/// Where `text` cannot be a comment, or adding it is refused; or as `Scenario::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was added to it")]
fn the_comment_was_added_to_it(world: &mut Commentaries, text: String) {
    let (text, id) = (text_from(&text).expect("a comment"), CommentId::mint());
    world.scenario.happened(|commentary, by, at| {
        commentary
            .add_comment(&id, &text, by, at)
            .expect("an added comment");
    });
}

/// Keeps in the stream the comment `text` being added as the comment `id`.
///
/// # Panics
///
/// Where `text` cannot be a comment, `id` is not a comment's id, or adding it is refused; or as
/// `Scenario::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was added to it as {string}")]
fn the_comment_was_added_to_it_as(world: &mut Commentaries, text: String, id: String) {
    let (text, id) = (
        text_from(&text).expect("a comment"),
        CommentId::from_str(&id).expect("a comment id"),
    );
    world.scenario.happened(|commentary, by, at| {
        commentary
            .add_comment(&id, &text, by, at)
            .expect("an added comment");
    });
}

// The comment is named by what it said when it was added or edited to say it, which the
// stream holds even of a comment since deleted, so that a scenario can ask for one that is
// gone.
/// The id of the comment the stream says was added or edited to say `text`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, or the id it holds of it is not a comment's
/// id.
pub(super) fn id_of_the_comment_saying(world: &Commentaries, text: &str) -> CommentId {
    let said = world.scenario.stream.iter().find_map(|event| match event {
        Event::CommentaryCommentAdded(said) if said.text == text => Some(&said.comment_id),
        Event::CommentaryCommentEdited(said) if said.text == text => Some(&said.comment_id),
        _ => None,
    });
    let Some(id) = said else {
        panic!("no comment was ever said to say {text:?}");
    };
    CommentId::from_str(id).expect("a comment id")
}

// Kept as another thing might have kept it, which nothing asked of a commentary would have:
// the events are written into the stream as they are, without asking the commentary.
/// Keeps in the stream the comment `text` being added as `id`, as they are written.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given(expr = "the comment {string} was kept as added as {string}")]
fn the_comment_was_kept_as_added_as(world: &mut Commentaries, text: String, id: String) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentAdded(CommentaryCommentAdded {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: id,
            text,
        }));
}

/// Keeps in the stream a comment nobody added being edited to say `text`.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given(expr = "a comment nobody added was kept as edited to {string}")]
fn a_comment_nobody_added_was_kept_as_edited_to(world: &mut Commentaries, text: String) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentEdited(CommentaryCommentEdited {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: CommentId::mint().to_string(),
            text,
        }));
}

/// Keeps in the stream the comment `text` being edited to say `edited`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, `edited` cannot be a comment, or editing it
/// is refused; or as `id_of_the_comment_saying` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was edited to {string}")]
fn the_comment_was_edited_to(world: &mut Commentaries, text: String, edited: String) {
    let id = id_of_the_comment_saying(world, &text);
    let edited = text_from(&edited).expect("a comment");
    world.scenario.happened(|commentary, by, at| {
        commentary
            .edit_comment(&id, &edited, by, at)
            .expect("an edited comment");
    });
}

/// Keeps in the stream the comment `text` being deleted.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, or deleting it is refused; or as
/// `id_of_the_comment_saying` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was deleted")]
fn the_comment_was_deleted(world: &mut Commentaries, text: String) {
    let id = id_of_the_comment_saying(world, &text);
    world.scenario.happened(|commentary, by, at| {
        commentary
            .delete_comment(&id, by, at)
            .expect("a deleted comment");
    });
}
