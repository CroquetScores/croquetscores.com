//! The steps of `commentary.feature`, in `tournaments/commentary/commentary.steps.rs`: the ids
//! given, the commentary to be started, and its tournament's other commentaries.

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::given;
use std::str::FromStr;

use super::Commentaries;

/// Names the id the commentary is started as.
///
/// # Panics
///
/// Where `written` is not a commentary's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary id {string}")]
fn the_commentary_id(world: &mut Commentaries, written: String) {
    world.scenario.id = Some(CommentaryId::from_str(&written).expect("a commentary id"));
}

/// Names the id the next comment added is added as.
///
/// # Panics
///
/// Where `written` is not a comment's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment id {string}")]
fn the_comment_id(world: &mut Commentaries, written: String) {
    world.comment_id = Some(CommentId::from_str(&written).expect("a comment id"));
}

/// Names the tournament the commentary is started on.
///
/// # Panics
///
/// Where `written` is not a tournament's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary is to be started on the tournament {string}")]
fn the_commentary_is_to_be_started_on(world: &mut Commentaries, written: String) {
    world.tournament = Some(TournamentId::from_str(&written).expect("a tournament id"));
}

// Said of whoever asks, after a stream may have been made by another: the account that
// asks is the one that is said last.
/// Names the account that asks.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Commentaries, written: String) {
    world.scenario.account = Some(AccountId::from_str(&written).expect("an account"));
}

#[given(expr = "the tournament's other commentaries are called {string}")]
fn the_tournaments_other_commentaries_are_called(world: &mut Commentaries, title: String) {
    world.taken.titles.push(title);
}

#[given(expr = "the tournament's other commentaries are found at {string}")]
fn the_tournaments_other_commentaries_are_found_at(world: &mut Commentaries, slug: String) {
    world.taken.slugs.push(slug);
}

/// Says the tournament's other commentaries are found at `first`, and at `first` followed by each
/// number from `-01` to `-99`.
///
/// # Panics
///
/// Where `last` is not `first` followed by `-99`, which is the only range this says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the tournament's other commentaries are found at every slug from {string} to {string}"
)]
fn the_tournaments_other_commentaries_are_found_at_every_slug(
    world: &mut Commentaries,
    first: String,
    last: String,
) {
    assert_eq!(
        last,
        format!("{first}-99"),
        "the range is one slug and its 99"
    );
    world.taken.slugs.push(first.clone());
    world
        .taken
        .slugs
        .extend((1..=99).map(|number| format!("{first}-{number:02}")));
}
