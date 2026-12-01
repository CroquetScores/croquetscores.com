//! What a player in a competition is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a player in a competition's id names: written `competition-player/`, then a
/// uuid. Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct CompetitionPlayerKind;

impl IdKind for CompetitionPlayerKind {
    const KIND: &'static str = "competition-player";
}

/// What a player in a competition is known by.
pub type CompetitionPlayerId = Id<CompetitionPlayerKind>;
