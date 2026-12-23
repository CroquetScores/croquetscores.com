//! The world and steps of the tournaments read model, in `support/read_models/by_tournament.rs`:
//! what it answers.

use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::{
    CommentaryListed, TournamentCommentaries as _,
};
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use cucumber::{then, when};
use std::sync::Arc;

use super::Commentaries;

/// Looks for the commentaries of the tournament `name`, as they are listed and as a reader is shown
/// them.
///
/// # Panics
///
/// Where the last rebuild failed, the scenario's database cannot be made or reached, or looking
/// fails.
#[when(expr = "the commentaries of {string} are looked for")]
async fn looked_for(world: &mut Commentaries, name: String) {
    world.assert_not_failed_rebuild();
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let found = standing
        .unit_of_work
        .in_transaction(|| async { read_model.listed(&tournament).await })
        .await
        .expect("looked for");
    let shown = standing
        .unit_of_work
        .in_transaction(|| async { read_model.of(&tournament).await })
        .await
        .expect("looked for");
    world.found = found;
    world.shown = shown;
}

/// Looks for the titles and slugs taken by the commentaries of the tournament `name`.
///
/// # Panics
///
/// As `Commentaries::look_for_taken` does: where the last rebuild failed, the scenario's database
/// cannot be made or reached, or looking fails.
#[when(expr = "the titles and slugs taken by the commentaries of {string} are looked for")]
async fn taken_looked_for(world: &mut Commentaries, name: String) {
    world.look_for_taken(&name, None).await;
}

/// As the commentary started with the title `title` asks, which is not told of its own.
///
/// # Panics
///
/// Where no commentary was started called `title`, or as `Commentaries::look_for_taken` does: where
/// the last rebuild failed, the scenario's database cannot be made or reached, or looking fails.
#[when(
    expr = "the titles and slugs taken by the commentaries of {string} other than {string} are looked for"
)]
async fn taken_looked_for_by(world: &mut Commentaries, name: String, title: String) {
    let asking = world.started[world.started_called(&title)].1.clone();
    world.look_for_taken(&name, Some(asking)).await;
}

impl Commentaries {
    /// Looks for the titles and slugs taken by the commentaries of the tournament `name`, other
    /// than `except`'s.
    ///
    /// # Panics
    ///
    /// Where the last rebuild failed, the scenario's database cannot be made or reached, as
    /// `ScenarioDatabase::create` says, or looking fails.
    async fn look_for_taken(&mut self, name: &str, except: Option<CommentaryId>) {
        self.assert_not_failed_rebuild();
        let tournament = self.tournament_called(name);
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        self.taken = Some(
            standing
                .unit_of_work
                .in_transaction(|| async { read_model.taken(&tournament, except.as_ref()).await })
                .await
                .expect("looked for"),
        );
    }
}

/// The commentary listed with the title `title` among those found.
///
/// # Panics
///
/// Where none was found with the title `title`.
pub(super) fn found<'a>(world: &'a Commentaries, title: &str) -> &'a CommentaryListed {
    world
        .found
        .iter()
        .find(|listed| listed.title == title)
        .unwrap_or_else(|| panic!("{title} is not found: {:?}", world.found))
}

/// Listed, and among those a reader is shown, which a forgotten writer's is not.
///
/// # Panics
///
/// Where the commentary `title` was not found, or is listed but not shown.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary {string} is found")]
fn is_found(world: &mut Commentaries, title: String) {
    let id = &found(world, &title).id;
    assert!(
        world.shown.iter().any(|shown| shown.id == *id),
        "{title} is not shown: {:?}",
        world.shown
    );
}

/// Checks the first commentary found is `title`.
///
/// # Panics
///
/// Where no commentary was found, or the first is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first commentary found is {string}")]
fn first_found(world: &mut Commentaries, title: String) {
    assert_eq!(
        world.found.first().map(|listed| listed.title.as_str()),
        Some(title.as_str())
    );
}

/// Checks the second commentary found is `title`.
///
/// # Panics
///
/// Where fewer than two commentaries were found, or the second is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second commentary found is {string}")]
fn second_found(world: &mut Commentaries, title: String) {
    assert_eq!(
        world.found.get(1).map(|listed| listed.title.as_str()),
        Some(title.as_str())
    );
}

/// Checks no commentary is shown, and none is listed but a forgotten writer's.
///
/// # Panics
///
/// Where a commentary is shown, or one listed is written by a writer who was not forgotten.
#[then(expr = "no commentaries are found")]
fn none_found(world: &mut Commentaries) {
    assert!(world.shown.is_empty(), "{:?}", world.shown);
    // Nor is any listed, but a forgotten writer's, whose title and slug it still holds.
    let listed_of_others: Vec<&CommentaryListed> = world
        .found
        .iter()
        .filter(|listed| {
            !world
                .forgotten
                .iter()
                .any(|(account, _)| *account == listed.writer)
        })
        .collect();
    assert!(listed_of_others.is_empty(), "{listed_of_others:?}");
}

/// Checks `count` commentaries are listed, and `count` shown.
///
/// # Panics
///
/// Where another number are listed or shown.
#[then(expr = "{int} commentary is found")]
fn count_found(world: &mut Commentaries, count: usize) {
    assert_eq!(world.found.len(), count, "{:?}", world.found);
    assert_eq!(world.shown.len(), count, "{:?}", world.shown);
}

/// Checks the commentary `title` found is at `slug`.
///
/// # Panics
///
/// Where the commentary `title` was not found, or is at another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary {string} found is at {string}")]
fn found_at(world: &mut Commentaries, title: String, slug: String) {
    assert_eq!(found(world, &title).slug, slug);
}

/// Checks the commentary `title` found is written by `writer`.
///
/// # Panics
///
/// Where the commentary `title` was not found, or is written by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary {string} found is written by {string}")]
fn found_written_by(world: &mut Commentaries, title: String, writer: String) {
    assert_eq!(found(world, &title).writer, writer);
}

/// Checks the commentary `title` found last changed at `moment`, as it is listed and as a reader is
/// shown it.
///
/// # Panics
///
/// Where the commentary `title` was not found, is not shown, or last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary {string} found last changed at {string}")]
fn found_last_changed(world: &mut Commentaries, title: String, moment: String) {
    let listed = found(world, &title);
    assert_eq!(listed.changed_at.to_iso_string(), moment);
    // As a reader is shown it as well, which every page of the tournament marks its commentaries
    // by.
    let shown = world.shown.iter().find(|shown| shown.id == listed.id);
    assert_eq!(
        shown.map(|shown| shown.changed_at.to_iso_string()),
        Some(moment),
        "{:?}",
        world.shown
    );
}

/// Checks the first commentary found last changed at `moment`.
///
/// # Panics
///
/// Where no commentary was found, or the first last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first commentary found last changed at {string}")]
fn first_found_last_changed(world: &mut Commentaries, moment: String) {
    let first = world.found.first().expect("No commentary was found.");
    assert_eq!(first.changed_at.to_iso_string(), moment);
}

/// Checks the commentary `title` found last changed no later than the database's now.
///
/// # Panics
///
/// Where the commentary `title` was not found or last changed later, or where the scenario's
/// database cannot be made or reached, or does not answer.
#[then(expr = "the commentary {string} found last changed no later than now")]
async fn found_last_changed_by_now(world: &mut Commentaries, title: String) {
    let at = found(world, &title).changed_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at.to_millis() <= now, "{at:?}");
}

/// The titles and slugs found taken.
///
/// # Panics
///
/// Where nothing has been looked for yet.
fn the_taken(world: &Commentaries) -> &CommentariesTaken {
    world.taken.as_ref().expect("Nothing has been looked for.")
}

/// Checks the title `title` is among those taken.
///
/// # Panics
///
/// Where it is not, or nothing has been looked for yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the title {string} is among those taken")]
fn title_taken(world: &mut Commentaries, title: String) {
    assert!(
        the_taken(world).titles.contains(&title),
        "{:?}",
        world.taken
    );
}

/// Checks the title `title` is not among those taken.
///
/// # Panics
///
/// Where it is, or nothing has been looked for yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the title {string} is not among those taken")]
fn title_not_taken(world: &mut Commentaries, title: String) {
    assert!(
        !the_taken(world).titles.contains(&title),
        "{:?}",
        world.taken
    );
}

/// Checks the slug `slug` is not among those taken.
///
/// # Panics
///
/// Where it is, or nothing has been looked for yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the slug {string} is not among those taken")]
fn slug_not_taken(world: &mut Commentaries, slug: String) {
    assert!(!the_taken(world).slugs.contains(&slug), "{:?}", world.taken);
}

/// Checks the slug `slug` is among those taken.
///
/// # Panics
///
/// Where it is not, or nothing has been looked for yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the slug {string} is among those taken")]
fn slug_taken(world: &mut Commentaries, slug: String) {
    assert!(the_taken(world).slugs.contains(&slug), "{:?}", world.taken);
}

/// Checks no title and no slug is taken.
///
/// # Panics
///
/// Where any is, or nothing has been looked for yet.
#[then(expr = "nothing is taken")]
fn nothing_taken(world: &mut Commentaries) {
    let taken = the_taken(world);
    assert!(
        taken.titles.is_empty() && taken.slugs.is_empty(),
        "{taken:?}"
    );
}
