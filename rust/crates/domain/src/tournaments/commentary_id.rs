//! What a commentary on a tournament is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a commentary's id names: written `commentary/`, then a uuid.
/// Named for the kind and not for the aggregate, which has its own name.
#[derive(Debug)]
pub struct CommentaryKind;

impl IdKind for CommentaryKind {
    const KIND: &'static str = "commentary";
}

/// What a commentary on a tournament is known by.
pub type CommentaryId = Id<CommentaryKind>;
