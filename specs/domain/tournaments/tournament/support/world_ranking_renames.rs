//! The steps of the tournament's features about the world ranking names it changed to follow the
//! rankings (`world_ranking_renames.feature`): what the tournament tells of the changes.

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::WorldRankingRename;
use cucumber::then;

use super::Tournaments;

/// The world ranking rename the tournament tells `place`, "first" or "second".
///
/// # Panics
///
/// Where the scenario has no tournament, or it tells fewer.
fn rename_told(world: &Tournaments, place: &str) -> WorldRankingRename {
    let at = usize::from(place == "second");
    let told = world.tournament().world_ranking_renames();
    told.get(at)
        .cloned()
        .unwrap_or_else(|| panic!("the tournament tells only {told:?}"))
}

/// Checks that the tournament tells `count` world ranking renames.
///
/// # Panics
///
/// Where the scenario has no tournament, or it tells another number.
#[then(regex = r"^the tournament tells (\d+) world ranking renames?$")]
fn the_tournament_tells_renames(world: &mut Tournaments, count: usize) {
    let told = world.tournament().world_ranking_renames();
    assert_eq!(told.len(), count, "the tournament tells {told:?}");
}

/// Checks that the tournament tells no world ranking renames.
///
/// # Panics
///
/// Where the scenario has no tournament, or it tells any.
#[then("the tournament tells no world ranking renames")]
fn the_tournament_tells_no_renames(world: &mut Tournaments) {
    let told = world.tournament().world_ranking_renames();
    assert!(told.is_empty(), "the tournament tells {told:?}");
}

/// Checks that the rename told `place` is of the player called `name` now.
///
/// # Panics
///
/// Where the scenario has no tournament, it tells no rename `place`, or that one is of another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) world ranking rename is of the player "([^"]*)"$"#)]
fn the_rename_is_of_the_player(world: &mut Tournaments, place: String, name: String) {
    assert_eq!(rename_told(world, &place).player, name);
}

/// Checks that the rename told `place` is of a player of the team called `team` now.
///
/// # Panics
///
/// Where the scenario has no tournament, it tells no rename `place`, or that one is of another
/// team's player or of a player in no team.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) world ranking rename is of a player of the team "([^"]*)"$"#)]
fn the_rename_is_of_a_player_of_the_team(world: &mut Tournaments, place: String, team: String) {
    assert_eq!(rename_told(world, &place).team, Some(team));
}

/// Checks that the rename told `place` was from the world ranking name `known`.
///
/// # Panics
///
/// Where the scenario has no tournament, it tells no rename `place`, or that one was from another
/// name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) world ranking rename was from "([^"]*)"$"#)]
fn the_rename_was_from(world: &mut Tournaments, place: String, known: String) {
    assert_eq!(rename_told(world, &place).from, known);
}

/// Checks that the rename told `place` was to the world ranking name `known`.
///
/// # Panics
///
/// Where the scenario has no tournament, it tells no rename `place`, or that one was to another
/// name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) world ranking rename was to "([^"]*)"$"#)]
fn the_rename_was_to(world: &mut Tournaments, place: String, known: String) {
    assert_eq!(rename_told(world, &place).to, known);
}

/// Checks that the rename told `place` was made `count` milliseconds after the start of 1970.
///
/// # Panics
///
/// Where `count` is not a moment a date can hold, the scenario has no tournament, it tells no
/// rename `place`, or that one was made at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the (first|second) world ranking rename was made (\d+) milliseconds after the start of 1970$"
)]
fn the_rename_was_made_at(world: &mut Tournaments, place: String, count: i64) {
    let at = ReadOnlyDate::from_millis(count).expect("a moment");
    assert_eq!(rename_told(world, &place).at, at);
}
