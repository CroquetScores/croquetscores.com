//! The steps of the tournament's features about its players: what a player is to be added as or
//! updated to, what happened to the stream's players, what is asked of a player, and what the
//! players are and what the tournament recorded of them.

// The steps, each part of what the features say in a module of its own.
#[path = "players/are.rs"]
mod are;
#[path = "players/asked.rs"]
mod asked;
#[path = "players/happened.rs"]
mod happened;
#[path = "players/pairs.rs"]
mod pairs;
#[path = "players/recorded.rs"]
mod recorded;
#[path = "players/to_be.rs"]
mod to_be;

use std::str::FromStr;

use croquetscores_domain::tournaments::tournament::Tournament;
use croquetscores_domain::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerId};

use super::{
    PlayerSaid, Tournaments, code_of, direction_of, first_recorded_is, position_of, team_having,
    team_player_named,
};

/// The player of `tournament` called `name`.
///
/// # Panics
///
/// Where `tournament` has no player called `name`.
fn player_named(tournament: &Tournament, name: &str) -> TournamentPlayer {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("the tournament has no player {name}"))
        .clone()
}

/// The tournament player id written as `written`.
///
/// # Panics
///
/// Where `written` is not a tournament player id.
fn player_id(written: &str) -> TournamentPlayerId {
    TournamentPlayerId::from_str(written).expect("a tournament player id")
}

impl Tournaments {
    /// The player called `name` of the tournament the stream makes, where `player_named` is the
    /// player of a tournament in hand.
    ///
    /// # Panics
    ///
    /// Where the stream does not make a tournament, as `stream` says or by being refused, or the
    /// tournament has no player called `name`.
    fn player_of(&mut self, name: &str) -> TournamentPlayer {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        player_named(&tournament, name)
    }
}

// What it is asked of a player ------------------------------------------------------

// What it recorded, and what the players are ------------------------------------------
