//! The steps of `commentary.feature`, in `tournaments/commentary/commentary.steps.rs`: streams kept
//! as nothing asked of a commentary would have kept them, and the commentary rebuilt from one.

use croquetscores_domain::events::{CommentaryCommentAdded, Event};
use croquetscores_domain::tournaments::commentary::CommentId;
use cucumber::{given, when};

use super::Commentaries;

/// A stream that does not begin by starting the commentary, so is not a commentary's.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given("a stream that begins with a comment being added")]
fn a_stream_that_begins_with_a_comment_being_added(world: &mut Commentaries) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentAdded(CommentaryCommentAdded {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: CommentId::mint().to_string(),
            text: "Sam is two hoops up".to_owned(),
        }));
}

/// Says the stream holds nothing, as it does until something is kept in it.
///
/// # Panics
///
/// Where something has been kept in it.
#[expect(
    clippy::assert_is_empty,
    reason = "`assert_eq!` would change the step's failure message"
)]
#[given("a stream with nothing kept in it")]
fn a_stream_with_nothing_kept_in_it(world: &mut Commentaries) {
    assert!(world.scenario.stream.is_empty());
}

/// Writes `moment` over when the last thing kept happened.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary's.
#[given(expr = "the last thing kept has the moment {string}")]
fn the_last_thing_kept_has_the_moment(world: &mut Commentaries, moment: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.occurred_at = moment,
        Event::CommentaryTitleChanged(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentAdded(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentEdited(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentDeleted(kept) => kept.occurred_at = moment,
        other => panic!("not a commentary's: {other:?}"),
    }
}

/// Writes `slug` over where the last thing kept says the commentary is found.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the slug {string}")]
fn the_last_thing_kept_has_the_slug(world: &mut Commentaries, slug: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.slug = slug,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `title` over the title the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started or its
/// title being changed.
#[given(expr = "the last thing kept has the title {string}")]
fn the_last_thing_kept_has_the_title(world: &mut Commentaries, title: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.title = title,
        Event::CommentaryTitleChanged(kept) => kept.title = title,
        other => panic!("not a commentary being started or its title changed: {other:?}"),
    }
}

/// Writes `tournament` over the tournament the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the tournament {string}")]
fn the_last_thing_kept_has_the_tournament(world: &mut Commentaries, tournament: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.tournament_id = tournament,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `writer` over the writer the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the writer {string}")]
fn the_last_thing_kept_has_the_writer(world: &mut Commentaries, writer: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.writer = writer,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `comment_id` over the comment the last thing kept is of.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a comment's.
#[given(expr = "the last thing kept has the comment id {string}")]
fn the_last_thing_kept_has_the_comment_id(world: &mut Commentaries, comment_id: String) {
    match world.scenario.last_kept() {
        Event::CommentaryCommentAdded(kept) => kept.comment_id = comment_id,
        Event::CommentaryCommentEdited(kept) => kept.comment_id = comment_id,
        Event::CommentaryCommentDeleted(kept) => kept.comment_id = comment_id,
        other => panic!("not a comment's: {other:?}"),
    }
}

/// Writes `text` over what the last thing kept says the comment says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a comment being added or edited.
#[given(expr = "the last thing kept has the text {string}")]
fn the_last_thing_kept_has_the_text(world: &mut Commentaries, text: String) {
    match world.scenario.last_kept() {
        Event::CommentaryCommentAdded(kept) => kept.text = text,
        Event::CommentaryCommentEdited(kept) => kept.text = text,
        other => panic!("not a comment being added or edited: {other:?}"),
    }
}

/// Rebuilds the commentary from its stream, keeping what refuses it.
///
/// # Panics
///
/// As `Scenario::rebuilt` says.
#[given("the commentary is rebuilt from its stream")]
#[when("the commentary is rebuilt from its stream")]
fn the_commentary_is_rebuilt_from_its_stream(world: &mut Commentaries) {
    let made = world.scenario.rebuilt();
    world.scenario.keep(made);
}
