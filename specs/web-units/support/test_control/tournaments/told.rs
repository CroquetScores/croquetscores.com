//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: what the control tells of a tournament.

use super::super::{
    COMPETITIONS_KEPT, NOTES_KEPT, TOURNAMENTS_KEPT, TestControlSite, asked_of_the_control,
    read_whole, with_the_field,
};
use cucumber::{then, when};

/// Asks the control what the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("what the tournament holds is asked for")]
async fn what_the_tournament_holds_is_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(TOURNAMENTS_KEPT, "id", &id)).await;
}

/// The first block among what the tournament was told to hold.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not JSON or tells of no block with an id, or,
/// as `asked_of_the_control` does, where the site was given no token or the control's answer is not
/// `200 OK`.
#[when("the games of the block are asked for")]
async fn the_games_of_the_block_are_asked_for(world: &mut TestControlSite) {
    let held = read_whole(world);
    let block = held["competitions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|each| each["kind"] == "block")
        .expect("The tournament holds no block.");
    let id = block["id"].as_str().expect("an id told").to_owned();
    asked_of_the_control(world, with_the_field(COMPETITIONS_KEPT, "id", &id)).await;
}

/// Asks the control for the notes the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("the notes the tournament holds are asked for")]
async fn the_notes_are_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(NOTES_KEPT, "id", &id)).await;
}

/// Checks that the control told of the block `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string}")]
fn it_is_told_to_hold_the_block(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions
            .iter()
            .any(|each| each["name"] == name.as_str() && each["kind"] == "block"),
        "{held}"
    );
}

/// Checks that the control told of the block `name`, played as Advantage.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name` played as Advantage.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string} played as Advantage")]
fn it_is_told_to_hold_the_block_played_as_advantage(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions.iter().any(|each| each["name"] == name.as_str()
            && each["kind"] == "block"
            && each["rules"]["advantage"] == true),
        "{held}"
    );
}

/// Checks that the control told of the player `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no player called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the player {string}")]
fn it_is_told_to_hold_the_player(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players.iter().any(|each| each["name"] == name.as_str()),
        "{held}"
    );
}

/// Checks that the control told that what it told of is not archived.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// does not tell that it is not archived.
#[then("it is told not to be archived")]
fn it_is_told_not_to_be_archived(world: &mut TestControlSite) {
    let held = read_whole(world);
    assert_eq!(held["archived"], false, "{held}");
}

/// Checks that the control told of a game written `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold a game written {string} to {string}")]
fn it_is_told_to_hold_a_game_written(world: &mut TestControlSite, winner: String, loser: String) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerWritten"] == winner.as_str()
                && game["loserWritten"] == loser.as_str()),
        "{held}"
    );
}

/// Checks that the control told of a game won `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[then(expr = "it is told to hold a game won {int} to {int}")]
fn it_is_told_to_hold_a_game_won(world: &mut TestControlSite, winner: u64, loser: u64) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerScore"] == winner && game["loserScore"] == loser),
        "{held}"
    );
}

/// Checks that the control told of `count` players.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of more or fewer players than `count`.
#[then(regex = r"^it is told to hold (\d+) players?$")]
fn it_is_told_to_hold_players(world: &mut TestControlSite, count: usize) {
    let held = read_whole(world);
    let players = held["players"].as_array().map_or(0, Vec::len);
    assert_eq!(players, count, "{held}");
}

/// Checks that the control told of a player who carries forward `wins` match wins.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such player.
#[then(expr = "it is told that a player carries forward {int} match wins")]
fn a_player_carries_forward(world: &mut TestControlSite, wins: u64) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players
            .iter()
            .any(|player| player["carryForward"]["matchWins"] == wins),
        "{held}"
    );
}

/// Checks that the control told of the note called `title` saying `description`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such note.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the note {string} saying {string}")]
fn it_is_told_to_hold_the_note(world: &mut TestControlSite, title: String, description: String) {
    let held = read_whole(world);
    let notes = held.as_array().cloned().unwrap_or_default();
    assert!(
        notes
            .iter()
            .any(|note| note["title"] == title.as_str()
                && note["description"] == description.as_str()),
        "{held}"
    );
}
