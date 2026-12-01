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

impl CompetitionPlayerId {
    /// The id every bye has: a bye is nobody, so it is the same id in every knockout.
    #[must_use]
    pub fn bye() -> Self {
        CompetitionPlayerId::read("competition-player/00000000-0000-0000-0000-000000000000")
            .expect("the bye's id is an id")
    }
}
