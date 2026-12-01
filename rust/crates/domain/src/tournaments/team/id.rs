//! What a team on a tournament is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a team's id names: written `team/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct TeamKind;

impl IdKind for TeamKind {
    const KIND: &'static str = "team";
}

/// What a team on a tournament is known by.
pub type TeamId = Id<TeamKind>;
