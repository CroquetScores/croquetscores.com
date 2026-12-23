//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! about a tournament's competitions: added, changed, archived and restored, and what is held of
//! them.

use cucumber::{given, then, when};
use serde_json::json;

use super::held::{changed_at_held, millis_of};
use super::{AT, HeldCompetition, HeldTournaments};

/// Adds the block `name`, counting towards no world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "the block {string} is added to {string}")]
async fn the_block_is_added(world: &mut HeldTournaments, name: String, called: String) {
    world.block_added(&called, &name, false).await;
}

/// Adds the block `name`, counting towards the world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "{string} has a competition {string} that counts towards the world rankings")]
async fn has_a_competition_that_counts(world: &mut HeldTournaments, called: String, name: String) {
    world.block_added(&called, &name, true).await;
}

/// Adds the block `name`, counting towards no world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(
    expr = "{string} has a competition {string} that does not count towards the world rankings"
)]
async fn has_a_competition_that_does_not_count(
    world: &mut HeldTournaments,
    called: String,
    name: String,
) {
    world.block_added(&called, &name, false).await;
}

/// Updates the block `name` of the tournament `called` to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `name` was added to `called` by a step of this file, or where the update
/// cannot be appended, as `HeldTournaments::block_updated` says.
#[given(
    expr = "the competition {string} of {string} is changed to count towards the world rankings"
)]
async fn changed_to_count(world: &mut HeldTournaments, name: String, called: String) {
    world
        .block_updated(&called, &name, |now| now["worldRankings"] = json!(true))
        .await;
}

/// Updates the block `name` of the tournament `called` not to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `name` was added to `called` by a step of this file, or where the update
/// cannot be appended, as `HeldTournaments::block_updated` says.
#[given(
    expr = "the competition {string} of {string} is changed not to count towards the world rankings"
)]
async fn changed_not_to_count(world: &mut HeldTournaments, name: String, called: String) {
    world
        .block_updated(&called, &name, |now| now["worldRankings"] = json!(false))
        .await;
}

impl HeldTournaments {
    /// Archived, a competition goes after the rest, as the tournament puts it, and is renamed
    /// `renamed` where it is given, as the tournament renames one whose name is to be used again.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, or the event cannot be appended,
    /// as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_archived(&mut self, called: &str, name: &str, renamed: Option<&str>) {
        let id = self.the_competition_made(name, called).id.clone();
        let order = self.next_competition_order(called);
        let mut data = json!({
            "createdBy": self.creator_of(called).value(),
            "occurredAt": AT,
            "competitionId": id,
            "order": order,
        });
        if let Some(renamed) = renamed {
            data["name"] = json!(renamed);
        }
        self.append_to(called, "tournament-competition-archived", &data)
            .await;
    }
}

/// Archives the competition `name` of the tournament `called`.
///
/// # Panics
///
/// Where no competition called `name` was added to `called`, where its creator cannot be found, or
/// where the event cannot be appended, as `HeldTournaments::competition_archived` says.
#[given(expr = "{string} has its competition {string} archived")]
async fn has_its_competition_archived(world: &mut HeldTournaments, called: String, name: String) {
    world.competition_archived(&called, &name, None).await;
}

impl HeldTournaments {
    /// The competition `name` of the tournament `called` restored, as the tournament restores one.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, or the event cannot be appended,
    /// as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_restored(&mut self, called: &str, name: &str) {
        let id = self.the_competition_made(name, called).id.clone();
        let data = json!({
            "createdBy": self.creator_of(called).value(),
            "occurredAt": AT,
            "competitionId": id,
        });
        self.append_to(called, "tournament-competition-restored", &data)
            .await;
    }
}

/// Restores the competition `name` of the tournament `called`.
///
/// # Panics
///
/// Where no competition called `name` was added to `called`, where its creator cannot be found, or
/// where the event cannot be appended, as `HeldTournaments::competition_restored` says.
#[given(expr = "{string} has its competition {string} restored")]
async fn has_its_competition_restored(world: &mut HeldTournaments, called: String, name: String) {
    world.competition_restored(&called, &name).await;
}

/// Each with the name of the tournament it is in, so a competition in none is not read back.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not answer the query.
#[when(expr = "the competitions are read back")]
async fn competitions_read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<(String, String, bool, bool)> = sqlx::query_as(
        "select c.competition_id, t.name, c.world_rankings, c.archived
           from competitions c
           join tournaments t using (tournament_id)
          order by c.competition_id",
    )
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    world.competitions_held = rows
        .into_iter()
        .map(
            |(id, tournament, world_rankings, archived)| HeldCompetition {
                id,
                tournament,
                world_rankings,
                archived,
            },
        )
        .collect();
}

/// Checks `count` competitions were read back.
///
/// # Panics
///
/// Where another number was read back.
#[then(regex = r"^(\d+) competitions? (?:is|are) found$")]
fn so_many_competitions_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(
        world.competitions_held.len(),
        count,
        "{:?}",
        world.competitions_held
    );
}

/// Checks the row of the competition `name` of `tournament` was last changed at `moment`.
///
/// # Panics
///
/// Where no competition called `name` was added to a tournament then called `tournament`, where
/// `moment` is not a moment, where the scenario's database cannot be made or reached or holds no
/// row of it, or where the row was last changed at another moment.
#[then(expr = "the competition {string} of {string} is held as last changed at {string}")]
async fn competition_held_last_changed_at(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    moment: String,
) {
    let id = world.the_competition_added(&name, &tournament).id.clone();
    let held = changed_at_held(world, "competitions", "competition_id", &id).await;
    assert_eq!(held, millis_of(&moment));
}

/// Checks the competition `name` is held as in the tournament `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as in another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as in {string}")]
fn competition_held_as_in(world: &mut HeldTournaments, name: String, tournament: String) {
    assert_eq!(world.held_competition(&name).tournament, tournament);
}

/// Checks the competition `name` is held as archived.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as archived")]
fn competition_held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.held_competition(&name).archived);
}

/// Checks the competition `name` is held as not archived.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as not archived")]
fn competition_held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.held_competition(&name).archived);
}

/// Checks the competition `name` is held as counting towards the world rankings.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as not counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as counting towards the world rankings")]
fn competition_held_as_counting(world: &mut HeldTournaments, name: String) {
    assert!(world.held_competition(&name).world_rankings);
}

/// Checks the competition `name` is held as not counting towards the world rankings.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as not counting towards the world rankings")]
fn competition_held_as_not_counting(world: &mut HeldTournaments, name: String) {
    assert!(!world.held_competition(&name).world_rankings);
}
