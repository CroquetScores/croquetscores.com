//! What a player in a competition is known by.

use std::str::FromStr;

use crate::id::{Id, IdKind};
use crate::tournaments::team_player::TeamPlayerId;

/// The kind of thing a player in a competition's id names: written `competition-player/`, then a
/// uuid. Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct CompetitionPlayerKind;

impl IdKind for CompetitionPlayerKind {
    const KIND: &'static str = "competition-player";
}

/// What a player in a competition is known by.
pub type CompetitionPlayerId = Id<CompetitionPlayerKind>;

// A player of a team, as a test's games know them: by their id in their team, since a test's players
// are its teams' and are not entered in it. The TypeScript site writes them so, and both sites read
// the one store.
impl From<&TeamPlayerId> for CompetitionPlayerId {
    fn from(player: &TeamPlayerId) -> Self {
        Self::of(player.value().to_owned())
    }
}

impl CompetitionPlayerId {
    /// The id every bye has: a bye is nobody, so it is the same id in every knockout.
    ///
    /// # Panics
    ///
    /// Where the bye's id, written here once, is not written as an id.
    #[must_use]
    pub fn bye() -> Self {
        CompetitionPlayerId::from_str("competition-player/00000000-0000-0000-0000-000000000000")
            .expect("the bye's id is an id")
    }
}
