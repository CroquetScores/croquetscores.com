//! What a comment written in a commentary is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a comment's id names: written `comment/`, then a uuid.
/// Named for the kind, as the other ids are.
#[derive(Debug)]
pub struct CommentKind;

impl IdKind for CommentKind {
    const KIND: &'static str = "comment";
}

/// What a comment written in a commentary is known by.
pub type CommentId = Id<CommentKind>;
