//! What the application wants of the place passwords are hashed.
//!
//! A password is never kept, only a hash of it, and nothing here hands a password back or writes
//! one anywhere. Which passwords are allowed is not the hasher's to say; it hashes whatever it is
//! given.

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// What checking a password against a hash found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordCheck {
    /// Whether the password is the one the hash was made from.
    pub matches: bool,
    /// Whether the hash was made some older way and should be made again from the password, now
    /// that it is known. Only ever said of a match.
    pub remake: bool,
}

/// Where passwords are hashed and checked.
#[async_trait]
pub trait PasswordHasher: Send + Sync + 'static {
    /// A hash of `password`, made today's way, with a salt of its own.
    ///
    /// # Errors
    ///
    /// The hasher's own failure.
    async fn hash(&self, password: &str) -> Result<String, Failure>;

    /// Whether `password` is the one `hash` was made from. No hash, or one nobody can read, matches
    /// nothing, and takes as long to say so as checking against a real hash does, so that signing
    /// in fails in the same time for an address nobody registered as for a wrong password.
    ///
    /// # Errors
    ///
    /// The hasher's own failure.
    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure>;
}
