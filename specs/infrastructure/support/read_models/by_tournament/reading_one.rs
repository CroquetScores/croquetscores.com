//! The world and steps of the tournaments read model, in `support/read_models/by_tournament.rs`:
//! reading one.

use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::{
    CommentRead, CommentaryRead, TournamentCommentaries as _,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{then, when};
use lookup::Lookup;
use std::sync::Arc;

use super::{Commentaries, lookup};

/// Reads the commentary of the tournament `name` at `slug`.
///
/// # Panics
///
/// Where the last rebuild failed, the scenario's database cannot be made or reached, or reading
/// fails.
#[when(expr = "the commentary of {string} at {string} is read")]
pub(super) async fn read(world: &mut Commentaries, name: String, slug: String) {
    world.assert_not_failed_rebuild();
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let read = standing
        .unit_of_work
        .in_transaction(|| async { read_model.read(&tournament, &slug).await })
        .await
        .expect("read");
    world.read = read.into();
}

/// The commentary that was read.
///
/// # Panics
///
/// Where nothing has been read yet, or no commentary was read.
fn the_read(world: &Commentaries) -> &CommentaryRead {
    world
        .read
        .expect_found("Nothing has been read.", "No commentary was read.")
}

/// The comment in `which` place, as "first" or "second", of the commentary read.
///
/// # Panics
///
/// Where `which` is neither "first" nor "second", nothing has been read yet, no commentary was
/// read, or it has no comment in that place.
fn comment_read<'a>(world: &'a Commentaries, which: &str) -> &'a CommentRead {
    let place = match which {
        "first" => 0,
        "second" => 1,
        other => panic!("{other} is no place."),
    };
    the_read(world)
        .comments
        .get(place)
        .unwrap_or_else(|| panic!("No {which} comment was read."))
}

/// The database's clock, in milliseconds from the start of 1970.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says, or
/// the database does not answer.
async fn now_in_millis(world: &mut Commentaries) -> i64 {
    let standing = world.standing().await;
    sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now")
}

/// Checks no commentary was read.
///
/// # Panics
///
/// Where one was read, or nothing has been read yet.
#[then(expr = "no commentary is read")]
fn none_read(world: &mut Commentaries) {
    assert_eq!(world.read, Lookup::NothingFound);
}

/// Checks the commentary read is titled `title`.
///
/// # Panics
///
/// Where it has another title, nothing has been read yet, or no commentary was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary read is {string}")]
fn read_titled(world: &mut Commentaries, title: String) {
    assert_eq!(the_read(world).title, title);
}

/// Checks the commentary read is at `slug`.
///
/// # Panics
///
/// Where it is at another slug, nothing has been read yet, or no commentary was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary read is at {string}")]
fn read_at(world: &mut Commentaries, slug: String) {
    assert_eq!(the_read(world).slug, slug);
}

/// Checks the commentary read is written by `writer`.
///
/// # Panics
///
/// Where it is written by another, nothing has been read yet, or no commentary was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary read is written by {string}")]
fn read_written_by(world: &mut Commentaries, writer: String) {
    assert_eq!(the_read(world).writer, writer);
}

/// Checks the commentary read is the one started as `title`.
///
/// # Panics
///
/// Where it is another, no commentary was started called `title`, nothing has been read yet, or no
/// commentary was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary read is the one started as {string}")]
fn read_is_started(world: &mut Commentaries, title: String) {
    let (_, id, _) = &world.started[world.started_called(&title)];
    assert_eq!(the_read(world).id, id.value());
}

/// Checks the commentary read has no comments.
///
/// # Panics
///
/// Where it has any, nothing has been read yet, or no commentary was read.
#[then(expr = "no comments are read")]
fn no_comments_read(world: &mut Commentaries) {
    assert!(
        the_read(world).comments.is_empty(),
        "{:?}",
        the_read(world).comments
    );
}

/// Checks the commentary read has `count` comments.
///
/// # Panics
///
/// Where it has another number, nothing has been read yet, or no commentary was read.
#[then(expr = "{int} comment(s) is/are read")]
fn count_read(world: &mut Commentaries, count: usize) {
    assert_eq!(the_read(world).comments.len(), count);
}

/// Checks the comment in `which` place of the commentary read says `text`.
///
/// # Panics
///
/// Where it says something else, or as `comment_read` does: where `which` is no place, nothing or
/// no commentary was read, or it has no comment in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment read says {string}")]
fn comment_says(world: &mut Commentaries, which: String, text: String) {
    assert_eq!(comment_read(world, &which).text, text);
}

/// Checks the comment in `which` place of the commentary read is the one added saying `text`.
///
/// # Panics
///
/// Where it is another, where no comment has said `text`, or as `comment_read` does: where `which`
/// is no place, nothing or no commentary was read, or it has no comment in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment read is the one added saying {string}")]
fn comment_is_added(world: &mut Commentaries, which: String, text: String) {
    assert_eq!(
        comment_read(world, &which).id,
        world.comment_said(&text).value()
    );
}

/// Checks the comment in `which` place of the commentary read was written at `moment`.
///
/// # Panics
///
/// Where it was written at another moment, or as `comment_read` does: where `which` is no place,
/// nothing or no commentary was read, or it has no comment in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment read was written at {string}")]
fn comment_written_at(world: &mut Commentaries, which: String, moment: String) {
    assert_eq!(
        comment_read(world, &which).written_at.to_iso_string(),
        moment
    );
}

/// Checks the comment in `which` place of the commentary read was never edited.
///
/// # Panics
///
/// Where it was edited, or as `comment_read` does: where `which` is no place, nothing or no
/// commentary was read, or it has no comment in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment read was never edited")]
fn comment_never_edited(world: &mut Commentaries, which: String) {
    assert_eq!(comment_read(world, &which).last_edited_at, None);
}

/// Checks the comment in `which` place of the commentary read was last edited at `moment`.
///
/// # Panics
///
/// Where it was never edited or last edited at another moment, or as `comment_read` does: where
/// `which` is no place, nothing or no commentary was read, or it has no comment in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment read was last edited at {string}")]
fn comment_edited_at(world: &mut Commentaries, which: String, moment: String) {
    assert_eq!(
        comment_read(world, &which)
            .last_edited_at
            .map(ReadOnlyDate::to_iso_string),
        Some(moment)
    );
}

// Not the moment the event says, which can be any, so no later than the database's now.
/// Checks the comment in `which` place of the commentary read was written no later than the
/// database's now.
///
/// # Panics
///
/// Where it was written later, where the scenario's database cannot be made or reached or does not
/// answer, or as `comment_read` does: where `which` is no place, nothing or no commentary was read,
/// or it has no comment in that place.
#[then(expr = "the {word} comment read was written no later than now")]
async fn comment_written_by_now(world: &mut Commentaries, which: String) {
    let at = comment_read(world, &which).written_at;
    assert!(at.to_millis() <= now_in_millis(world).await, "{at:?}");
}

/// Checks the comment in `which` place of the commentary read was last edited no later than the
/// database's now.
///
/// # Panics
///
/// Where it was never edited or last edited later, where the scenario's database cannot be made or
/// reached or does not answer, or as `comment_read` does: where `which` is no place, nothing or no
/// commentary was read, or it has no comment in that place.
#[then(expr = "the {word} comment read was last edited no later than now")]
async fn comment_edited_by_now(world: &mut Commentaries, which: String) {
    let at = comment_read(world, &which)
        .last_edited_at
        .expect("It was never edited.");
    assert!(at.to_millis() <= now_in_millis(world).await, "{at:?}");
}
