//! What a tournament-player on a tournament is known by.

use std::str::FromStr;

use crate::id::{Id, IdKind};

/// The kind of thing a tournament-player's id names: written `tournament-player/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct TournamentPlayerKind;

impl IdKind for TournamentPlayerKind {
    const KIND: &'static str = "tournament-player";
}

/// What a tournament-player on a tournament is known by.
pub type TournamentPlayerId = Id<TournamentPlayerKind>;

impl TournamentPlayerId {
    /// The tournament player a bye is: the same in every knockout, as the bye's id is.
    ///
    /// # Panics
    ///
    /// Where the bye's tournament player, written here once, is not written as an id.
    #[must_use]
    pub fn bye() -> Self {
        TournamentPlayerId::from_str("tournament-player/00000000-0000-0000-0000-000000000000")
            .expect("the bye's tournament player is an id")
    }
}
