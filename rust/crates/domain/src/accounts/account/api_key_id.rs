//! What one of an account's keys is known by, which is not the key: the id is shown in lists
//! and used to revoke, so it says nothing that would let anybody act as the key.

use crate::common::id::{Id, IdKind};

/// The kind of thing an api key's id names: written `api-key/`, then a uuid.
#[derive(Debug)]
pub struct ApiKeyKind;

impl IdKind for ApiKeyKind {
    const KIND: &'static str = "api-key";
}

/// What one of an account's keys is known by.
pub type ApiKeyId = Id<ApiKeyKind>;
