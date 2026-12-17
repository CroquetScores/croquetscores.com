//! What an anonymising is known by.

use crate::id::{Id, IdKind};

/// The kind of thing an anonymising's id names: written `anonymising/`, then a uuid. Named for the
/// kind and not for the anonymising, which is the aggregate's own name.
#[derive(Debug)]
pub struct AnonymisingKind;

impl IdKind for AnonymisingKind {
    const KIND: &'static str = "anonymising";
}

/// What an anonymising is known by.
pub type AnonymisingId = Id<AnonymisingKind>;
