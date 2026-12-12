//! The steps of `placings_of_block.feature`, carried out against
//! `rust/crates/application/src/operations/tournaments/placings_of_block.rs`. A player is named by
//! the name the scenario gave them, which is all a player is here, and the players are in the order
//! they were named, which is the block's order. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_application::operations::tournaments::placings_of_block::{
    DecidedMatch, PlacedPlayers, PlayerToPlace, TellsApartBy, place_players,
};
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Placings {
    best_of: Option<u32>,
    tie_break: Option<TieBreak>,
    players: Vec<PlayerToPlace>,
    matches: Vec<DecidedMatch>,
    placed: Option<PlacedPlayers>,
}

impl Placings {
    /// The player the scenario named `name`.
    ///
    /// # Panics
    ///
    /// Where the scenario named no player `name`.
    fn player(&mut self, name: &str) -> &mut PlayerToPlace {
        self.players
            .iter_mut()
            .find(|player| player.id == name)
            .unwrap_or_else(|| panic!("The scenario has no player {name}."))
    }

    /// How the players were placed.
    ///
    /// # Panics
    ///
    /// Where the players have not been placed yet.
    fn placed(&self) -> &PlacedPlayers {
        self.placed
            .as_ref()
            .expect("The players have not been placed.")
    }
}

/// Where in a list "first", "second" and the rest are.
///
/// # Panics
///
/// Where `ordinal` is not first, second, third, fourth or fifth.
fn place(ordinal: &str) -> usize {
    ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == ordinal)
        .unwrap_or_else(|| panic!("{ordinal} is no place in a list."))
}

// What the block is played as --------------------------------------------------------------------

/// Says what the block is the best of.
#[given(expr = "the block is the best of {int}")]
fn best_of(world: &mut Placings, games: u32) {
    world.best_of = Some(games);
}

/// Says the tie break the block is played with.
///
/// # Panics
///
/// Where `code` is not a tie break.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tie break {string}")]
fn tie_break(world: &mut Placings, code: String) {
    world.tie_break = Some(TieBreak::from_str(&code).expect("a tie break"));
}

// Its players, and what they have done ------------------------------------------------------------

/// Having played nothing, until the scenario says what they have.
#[given(expr = "the player {string}")]
fn the_player(world: &mut Placings, name: String) {
    world.players.push(PlayerToPlace {
        id: name,
        withdrawn: false,
        matches_won: 0,
        matches_lost: 0,
        net_games: 0,
        net_hoops: 0,
    });
}

/// Says how many matches the player `name` has won.
///
/// # Panics
///
/// Where the scenario named no player `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} has won {int} match(es)")]
fn has_won(world: &mut Placings, name: String, matches: i64) {
    world.player(&name).matches_won = matches;
}

/// Says how many matches the player `name` has lost.
///
/// # Panics
///
/// Where the scenario named no player `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} has lost {int} match(es)")]
fn has_lost(world: &mut Placings, name: String, matches: i64) {
    world.player(&name).matches_lost = matches;
}

/// Says the net games of the player `name`.
///
/// # Panics
///
/// Where the scenario named no player `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} has net games of {int}")]
fn net_games(world: &mut Placings, name: String, games: i64) {
    world.player(&name).net_games = games;
}

/// Says the net hoops of the player `name`.
///
/// # Panics
///
/// Where the scenario named no player `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} has net hoops of {int}")]
fn net_hoops(world: &mut Placings, name: String, hoops: i64) {
    world.player(&name).net_hoops = hoops;
}

/// Says the player `name` has withdrawn.
///
/// # Panics
///
/// Where the scenario named no player `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} has withdrawn")]
fn has_withdrawn(world: &mut Placings, name: String) {
    world.player(&name).withdrawn = true;
}

/// Who beat whom, and nothing more: the matches each has won and lost are said apart from it.
#[given(expr = "{string} has beaten {string} in a match")]
fn has_beaten(world: &mut Placings, winner: String, loser: String) {
    world.matches.push(DecidedMatch { winner, loser });
}

// Placing them -----------------------------------------------------------------------------------

/// Places the players.
///
/// # Panics
///
/// Where the scenario named no tie break, or did not say what the block is the best of.
#[when(expr = "the players are placed")]
fn the_players_are_placed(world: &mut Placings) {
    let tie_break = world.tie_break.expect("The scenario named no tie break.");
    world.placed = Some(place_players(
        &world.players,
        &world.matches,
        tie_break,
        world.best_of.expect("The scenario said no best-of."),
    ));
}

/// Checks the player placed at the place `ordinal` names is `name`.
///
/// # Panics
///
/// Where another, or nobody, is placed there, `ordinal` is no place in a list, or the players
/// have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player placed is {string}")]
fn placed_in(world: &mut Placings, ordinal: String, name: String) {
    assert_eq!(world.placed().ranked.get(place(&ordinal)), Some(&name));
}

/// Checks the place of the player `name`.
///
/// # Panics
///
/// Where they have another place, or none, or the players have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the place of {string} is {int}")]
fn place_of(world: &mut Placings, name: String, at: usize) {
    assert_eq!(
        world
            .placed()
            .placings
            .get(&name)
            .map(|placing| placing.place),
        Some(at)
    );
}

/// Checks the place of the player `name` is shared.
///
/// # Panics
///
/// Where it is not shared, or they have no place, or the players have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the place of {string} is shared")]
fn shared(world: &mut Placings, name: String) {
    assert_eq!(
        world
            .placed()
            .placings
            .get(&name)
            .map(|placing| placing.shared),
        Some(true)
    );
}

/// Checks the place of the player `name` is not shared.
///
/// # Panics
///
/// Where it is shared, or they have no place, or the players have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the place of {string} is not shared")]
fn not_shared(world: &mut Placings, name: String) {
    assert_eq!(
        world
            .placed()
            .placings
            .get(&name)
            .map(|placing| placing.shared),
        Some(false)
    );
}

/// Checks the player `name` has no place.
///
/// # Panics
///
/// Where they have one, or the players have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} has no place")]
fn no_place(world: &mut Placings, name: String) {
    assert_eq!(world.placed().placings.get(&name), None);
}

/// Checks what told the players apart at the place `ordinal` names.
///
/// # Panics
///
/// Where something else, or nothing, told them apart there, `what` is not net games, net hoops
/// or who beat who, `ordinal` is no place in a list, or the players have not been placed yet.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} thing that told the players apart is {string}")]
fn told_apart_by(world: &mut Placings, ordinal: String, what: String) {
    let by = match what.as_str() {
        "net games" => TellsApartBy::NetGames,
        "net hoops" => TellsApartBy::NetHoops,
        "who beat who" => TellsApartBy::WhoBeatWho,
        other => panic!("{other} tells nobody apart."),
    };
    assert_eq!(
        world.placed().tells_apart_by.get(place(&ordinal)),
        Some(&by)
    );
}

/// Checks nothing told the players apart.
///
/// # Panics
///
/// Where something did, or the players have not been placed yet.
#[then(expr = "nothing told the players apart")]
fn nothing_told_apart(world: &mut Placings) {
    assert_eq!(world.placed().tells_apart_by, Vec::new());
}

/// Checks some players are level on matches won.
///
/// # Panics
///
/// Where none are, or the players have not been placed yet.
#[then(expr = "some players are level on matches won")]
fn some_level(world: &mut Placings) {
    assert!(world.placed().level_on_matches_won);
}

/// Checks no players are level on matches won.
///
/// # Panics
///
/// Where some are, or the players have not been placed yet.
#[then(expr = "no players are level on matches won")]
fn none_level(world: &mut Placings) {
    assert!(!world.placed().level_on_matches_won);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Placings::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/application/operations/tournaments/placings_of_block.feature"
    )));
}
