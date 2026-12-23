//! The steps of the features in `cli/export_tournaments/` that check what a file says of who
//! played.

use super::file::{said_of, text_of};
use crate::accounts::Accounts;
use cucumber::then;

/// The text itself, since a list of nothing read as JSON is the same however it was written.
///
/// # Panics
///
/// Where the line says them otherwise, or the file has no line of its players; or, as `text_of`
/// does, where no folder for the export was made or the file cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} writes its players as {string}")]
fn writes_its_players_as(world: &mut Accounts, name: String, written: String) {
    let text = text_of(world, &name);
    let line = text
        .lines()
        .find(|line| line.starts_with("  \"players\": "))
        .unwrap_or_else(|| panic!("{name} does not say who played: {text}"));
    // Without the comma that says more follows, which is not what the scenario is about.
    assert_eq!(
        line.trim_end_matches(','),
        format!("  \"players\": {written}")
    );
}

/// The player the file last read calls `name`, or nothing where it names none.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the players; and where the
/// players are not a list.
fn player_said(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "players")
        .as_array()
        .expect("The players are not a list.")
        .iter()
        .find(|player| player["name"] == name)
        .cloned()
}

/// What the file last read says under `of` of the player it calls `name`.
///
/// # Panics
///
/// As `player_said` does, where no file has been read or its players are not a list; where the file
/// does not name the player; and where it says nothing under `of` for them.
fn said_of_player(world: &Accounts, name: &str, of: &str) -> serde_json::Value {
    let player = player_said(world, name)
        .unwrap_or_else(|| panic!("The file does not name the player {name}."));
    player
        .get(of)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {of} for {name}: {player}"))
}

/// Checks the first player the file last read names is `name`.
///
/// # Panics
///
/// Where it is another, or there is none; or, as `said_of` does, where no folder for the export was
/// made, no file has been read, or it says nothing of the players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player named is {string}")]
fn first_player_named(world: &mut Accounts, name: String) {
    let players = said_of(world, "players");
    assert_eq!(players[0]["name"], name);
}

/// Checks the file last read names the player `name`.
///
/// # Panics
///
/// Where it does not; or, as `player_said` does, where no folder for the export was made, no file
/// has been read, or it says nothing of the players or they are not a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the player {string}")]
fn names_the_player(world: &mut Accounts, name: String) {
    assert!(player_said(world, &name).is_some());
}

/// Checks the file last read does not name the player `name`.
///
/// # Panics
///
/// Where it does; or, as `player_said` does, where no folder for the export was made, no file has
/// been read, or it says nothing of the players or they are not a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the player {string}")]
fn does_not_name_the_player(world: &mut Accounts, name: String) {
    assert_eq!(player_said(world, &name), None);
}

/// Checks the file last read says the id of the player `name` is the one the tournament keeps them
/// by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `said_of_player` does, where no folder for the
/// export was made, no file has been read, it does not name the player, or it says no id for them.
#[then(
    expr = "the file says the id of the player {string} is the one the tournament keeps them by"
)]
async fn says_the_players_id(world: &mut Accounts, name: String) {
    let kept = world.tournament_player_called(&name).await;
    assert_eq!(said_of_player(world, &name, "playerId"), kept.to_string());
}

/// Checks the file last read says the player `name` represents `representing`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `representing` for
/// them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} represents {string}")]
fn says_represents(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(said_of_player(world, &name, "representing"), representing);
}

/// Checks the file last read says the player `name` represents nothing.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `representing` for
/// them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} represents nothing")]
fn says_represents_nothing(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "representing").is_null());
}

/// Checks the file last read says the world rankings know the player `name` as `known_as`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `worldRankingName`
/// for them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the world rankings know {string} as {string}")]
fn says_the_world_rankings_know(world: &mut Accounts, name: String, known_as: String) {
    assert_eq!(said_of_player(world, &name, "worldRankingName"), known_as);
}

/// Checks the file last read says the player `name` has the handicap `handicap`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `handicap` for
/// them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} has the handicap {string}")]
fn says_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(said_of_player(world, &name, "handicap"), handicap);
}

/// Checks the file last read says the player `name` has no handicap.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `handicap` for
/// them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} has no handicap")]
fn says_no_handicap(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "handicap").is_null());
}
