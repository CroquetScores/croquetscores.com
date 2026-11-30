//! What a tournament-player on a tournament is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a tournament-player's id names: written `tournament-player/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct TournamentPlayerKind;

impl IdKind for TournamentPlayerKind {
    const KIND: &'static str = "tournament-player";
}

/// What a tournament-player on a tournament is known by.
pub type TournamentPlayerId = Id<TournamentPlayerKind>;
