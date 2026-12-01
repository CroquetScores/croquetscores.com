//! What a note a tournament's managers write is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing a manager note's id names: written `manager-note/`, then a uuid.
/// Named for the kind and not for the note, which is the aggregate's own name.
#[derive(Debug)]
pub struct ManagerNoteKind;

impl IdKind for ManagerNoteKind {
    const KIND: &'static str = "manager-note";
}

/// What a note a tournament's managers write is known by.
pub type ManagerNoteId = Id<ManagerNoteKind>;
