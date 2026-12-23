//! The steps of `commentary.feature`, in `tournaments/commentary/commentary.steps.rs`: what it
//! recorded, and what it is.

use crate::support::aggregate_features;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::then;

use super::Commentaries;

/// Checks the commentary has recorded `count` events.
///
/// # Panics
///
/// Where there is no commentary, or it has recorded some other number of events.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Commentaries, count: usize) {
    assert_eq!(world.commentary().recorded().len(), count);
}

/// Checks the first thing the commentary recorded is its being started.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not its being started.
#[then("the first thing it recorded is a commentary being started")]
fn the_first_thing_it_recorded_is_being_started(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryStarted(_)));
}

/// Checks the first thing the commentary recorded is its title being changed.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not its title being changed.
#[then("the first thing it recorded is a commentary's title being changed")]
fn the_first_thing_it_recorded_is_a_title_being_changed(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryTitleChanged(_)));
}

/// Checks the first thing the commentary recorded is a comment being added.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being added.
#[then("the first thing it recorded is a comment being added")]
fn the_first_thing_it_recorded_is_a_comment_being_added(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentAdded(_)));
}

/// Checks the first thing the commentary recorded is a comment being edited.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being edited.
#[then("the first thing it recorded is a comment being edited")]
fn the_first_thing_it_recorded_is_a_comment_being_edited(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentEdited(_)));
}

/// Checks the first thing the commentary recorded is a comment being deleted.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being deleted.
#[then("the first thing it recorded is a comment being deleted")]
fn the_first_thing_it_recorded_is_a_comment_being_deleted(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentDeleted(_)));
}

/// Checks the commentary is known by `id`.
///
/// # Panics
///
/// Where there is no commentary, or it is not known by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is known by {string}")]
fn the_commentary_is_known_by(world: &mut Commentaries, id: String) {
    assert_eq!(world.commentary().id().value(), id);
}

/// Checks the commentary is on the tournament `id`.
///
/// # Panics
///
/// Where there is no commentary, or it is on another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is on the tournament {string}")]
fn the_commentary_is_on_the_tournament(world: &mut Commentaries, id: String) {
    assert_eq!(world.commentary().tournament().value(), id);
}

/// Checks the commentary is called `title`.
///
/// # Panics
///
/// Where there is no commentary, or it is not called `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is called {string}")]
fn the_commentary_is_called(world: &mut Commentaries, title: String) {
    assert_eq!(world.commentary().title().as_str(), title);
}

/// Checks the commentary's writer is `account`.
///
/// # Panics
///
/// Where there is no commentary, or its writer is another account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's writer is {string}")]
fn the_commentarys_writer_is(world: &mut Commentaries, account: String) {
    assert_eq!(world.commentary().writer().to_string(), account);
}

/// Checks the commentary is found at `slug`.
///
/// # Panics
///
/// Where there is no commentary, or it is not found at `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is found at {string}")]
fn the_commentary_is_found_at(world: &mut Commentaries, slug: String) {
    assert_eq!(world.commentary().slug().as_str(), slug);
}

/// Checks the commentary has no comments.
///
/// # Panics
///
/// Where there is no commentary, or it has a comment.
#[then("the commentary has no comments")]
fn the_commentary_has_no_comments(world: &mut Commentaries) {
    assert!(world.commentary().comments().is_empty());
}

/// Checks the commentary has a comment that says `text`.
///
/// # Panics
///
/// Where there is no commentary, or it has no comment that says `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary has the comment {string}")]
fn the_commentary_has_the_comment(world: &mut Commentaries, text: String) {
    assert!(
        world.comment_found_saying(&text).is_some(),
        "no comment says {text:?}"
    );
}

/// Checks the commentary has no comment that says `text`.
///
/// # Panics
///
/// Where there is no commentary, or it has a comment that says `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary does not have the comment {string}")]
fn the_commentary_does_not_have_the_comment(world: &mut Commentaries, text: String) {
    assert!(world.comment_found_saying(&text).is_none());
}

/// Checks the commentary's comment that says `text` is known by `id`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment is not known
/// by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} is known by {string}")]
fn the_commentarys_comment_is_known_by(world: &mut Commentaries, text: String, id: String) {
    assert_eq!(world.comment_saying(&text).id.value(), id);
}

/// Checks the commentary's comment that says `text` was written at `moment`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment was not
/// written at `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} was written at {string}")]
fn the_commentarys_comment_was_written_at(world: &mut Commentaries, text: String, moment: String) {
    assert_eq!(
        world.comment_saying(&text).written_at.to_iso_string(),
        moment
    );
}

/// Checks the commentary's comment that says `text` has not been edited.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment has been
/// edited.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} has not been edited")]
fn the_commentarys_comment_has_not_been_edited(world: &mut Commentaries, text: String) {
    assert!(world.comment_saying(&text).last_edited_at.is_none());
}

/// Checks the commentary's comment that says `text` has been edited.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment has not been
/// edited.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} has been edited")]
fn the_commentarys_comment_has_been_edited(world: &mut Commentaries, text: String) {
    assert!(world.comment_saying(&text).last_edited_at.is_some());
}

/// Checks the commentary's comment that says `text` was last edited at `moment`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment was not last
/// edited at `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} was last edited at {string}")]
fn the_commentarys_comment_was_last_edited_at(
    world: &mut Commentaries,
    text: String,
    moment: String,
) {
    assert_eq!(
        world
            .comment_saying(&text)
            .last_edited_at
            .map(ReadOnlyDate::to_iso_string),
        Some(moment)
    );
}

/// Checks the commentary's first comment says `text`.
///
/// # Panics
///
/// Where there is no commentary, it has no comments, or its first comment does not say `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's first comment is {string}")]
fn the_commentarys_first_comment_is(world: &mut Commentaries, text: String) {
    assert_eq!(world.commentary().comments()[0].text.as_str(), text);
}

/// Checks the commentary's second comment says `text`.
///
/// # Panics
///
/// Where there is no commentary, it has fewer than two comments, or its second comment does not say
/// `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's second comment is {string}")]
fn the_commentarys_second_comment_is(world: &mut Commentaries, text: String) {
    assert_eq!(world.commentary().comments()[1].text.as_str(), text);
}

// A refusal is of a title or a comment when one is made that could not be a commentary's,
// and of the commentary when it will not do what it is asked: the scenario says which in
// its words, and either way it is a code.
/// Checks what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking a rule other than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Commentaries, code: String) {
    assert_eq!(world.scenario.refusal.as_deref(), Some(code.as_str()));
}

/// Checks the last thing asked was not refused.
///
/// # Panics
///
/// Where it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Commentaries) {
    assert_eq!(world.scenario.refusal, None);
}

/// What the runner carries out of these steps: the aggregate's features, as
/// `aggregate_features` chooses them among those of its folder.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::aggregate::<Commentaries>(
        "specs/domain/tournaments/commentary",
        |path| aggregate_features::is_the_aggregates(path, file!()),
    )
}
