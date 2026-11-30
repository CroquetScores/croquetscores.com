//! What a tournament is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a tournament's id names: written `tournament/`, then a uuid. The
/// kind is the whole of the word before the slash, so a tournament player's id, which
/// begins with the same word, is not a tournament's. Named for the kind and not for
/// the tournament, which is the aggregate's own name.
#[derive(Debug)]
pub struct TournamentKind;

impl IdKind for TournamentKind {
    const KIND: &'static str = "tournament";
}

/// What a tournament is known by.
pub type TournamentId = Id<TournamentKind>;
