//! What a team-player is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a team-player's id names: written `team-player/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct TeamPlayerKind;

impl IdKind for TeamPlayerKind {
    const KIND: &'static str = "team-player";
}

/// What a team-player is known by.
pub type TeamPlayerId = Id<TeamPlayerKind>;
