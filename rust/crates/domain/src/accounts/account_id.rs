//! What an account is known by.

use crate::id::{Id, IdKind};

/// The kind of thing an account's id names: written `account/`, then a uuid.
#[derive(Debug)]
pub struct Account;

impl IdKind for Account {
    const KIND: &'static str = "account";
}

/// What an account is known by.
pub type AccountId = Id<Account>;
