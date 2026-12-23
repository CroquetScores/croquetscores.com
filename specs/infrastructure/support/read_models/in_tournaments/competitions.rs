//! The steps of a tournament's teams, their players and its competitions, in
//! `support/read_models/in_tournaments.rs`: its competitions.

use crate::held_tournaments::HeldTournaments;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::{TestDetails, TestPlayed};
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then};

use super::{named, one};

// A second of a name is the one the scenario means from there on, which is why it says "again".
/// Adds a competition of `kind` called `name` to `tournament`.
///
/// # Panics
///
/// Where `name` is not one a competition can have, or no tournament called `tournament` was
/// created, it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::add_block`, `Tournament::add_knockout`, `Tournament::add_swiss` or `named` does,
/// and each says why it does not.
#[given(regex = r#"^a (block|Swiss|knockout) called "([^"]*)" is added(?: again)? to "([^"]*)"$"#)]
async fn competition_added(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    tournament: String,
) {
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let called = named(&name);
            match kind.as_str() {
                "block" => each.add_block(
                    &id,
                    &called,
                    one(),
                    Rounds::new(1.0).expect("rounds"),
                    None,
                    None,
                    by,
                    at,
                ),
                "Swiss" => each.add_swiss(&id, &called, one(), None, by, at),
                _ => {
                    let draw = KnockoutDraw::new(2.0, &[1.0]).expect("a draw");
                    each.add_knockout(&id, &called, &draw, None, by, at)
                }
            }
        })
        .await;
}

// Remembered by its two teams' short names as they are when it is added, which is what a scenario
// goes on calling it.
/// Adds the test between the teams `first` and `second` to `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `first` or `second`, or no tournament called `tournament`
/// was created, it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where `Tournament::add_test`,
/// `Tournament::finishes` or `Tournament::starts` does, and each says why it does not.
#[given(expr = "the test between {string} and {string} is added to {string}")]
async fn test_added(
    world: &mut HeldTournaments,
    first: String,
    second: String,
    tournament: String,
) {
    let first = world.the_team_made(&first, &tournament).clone();
    let second = world.the_team_made(&second, &tournament).clone();
    let name = format!("{} v {}", first.short_name, second.short_name);
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TestDetails {
                first_team: &first.id,
                second_team: &second.id,
                starts: each.starts(),
                finishes: each.finishes(),
                expected_matches: ExpectedMatches::new(10.0).expect("matches"),
                best_of: one(),
                group: None,
                rules: None,
            };
            each.add_test(&id, &details, by, at)
        })
        .await;
}

/// Renames the block `name` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, `renamed` is not one a competition
/// can have, or no tournament called `tournament` was created, it refuses the change, or the read
/// models do not take what it records, as `HeldTournaments::done_to` says. Otherwise never in
/// practice: only where `Tournament::update_block` does, and it says why it does not.
#[given(expr = "the block {string} of {string} is renamed {string}")]
async fn block_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.update_block(
                &id,
                &named(&renamed),
                one(),
                Rounds::new(1.0).expect("rounds"),
                false,
                None,
                None,
                by,
                at,
            )
        })
        .await;
}

/// Archives the block or test `name` of `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_competition` does, and it says why it does not.
#[given(regex = r#"^the (?:block|test) "([^"]*)" is archived in "([^"]*)"$"#)]
async fn competition_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_competition(&id, &TestPlayed::default(), by, at)
        })
        .await;
}

/// Restores the block or test `name` of `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_competition` does, and it says why it does not.
#[given(regex = r#"^the (?:block|test) "([^"]*)" is restored in "([^"]*)"$"#)]
async fn competition_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_competition(&id, by, at)
        })
        .await;
}

/// Moves the block `name` of `tournament` up.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::move_competition` does, and it says why it does not.
#[given(expr = "the block {string} is moved up in {string}")]
async fn competition_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.move_competition(&id, Direction::Up, by, at)
        })
        .await;
}

/// Checks the read models refused the last event a scenario let be refused.
///
/// # Panics
///
/// Where no such event has been projected, or the read models took it.
#[then(expr = "projecting it is refused")]
fn projecting_it_is_refused(world: &mut HeldTournaments) {
    let projected = world
        .projected
        .as_ref()
        .expect("Nothing has been projected that could be refused.");
    assert!(projected.is_err(), "The read models took it.");
}
