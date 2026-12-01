//! What a competition on a tournament is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a competition's id names: written `competition/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct CompetitionKind;

impl IdKind for CompetitionKind {
    const KIND: &'static str = "competition";
}

/// What a competition on a tournament is known by.
pub type CompetitionId = Id<CompetitionKind>;
