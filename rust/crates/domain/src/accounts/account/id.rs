//! What an account is known by.

use crate::common::id::{Id, IdKind};

/// The kind of thing an account's id names: written `account/`, then a uuid. Named for the kind
/// and not for the account, which is the aggregate's own name.
#[derive(Debug)]
pub struct AccountKind;

impl IdKind for AccountKind {
    const KIND: &'static str = "account";
}

/// What an account is known by.
pub type AccountId = Id<AccountKind>;
