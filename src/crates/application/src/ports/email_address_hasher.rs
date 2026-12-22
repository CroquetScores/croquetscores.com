//! What an email address is found by without being kept: a hash of it, made with a key the whole
//! site shares, so that the address can be looked up and nobody holding the table can read it.

use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;

/// Hashes email addresses.
pub trait EmailAddressHasher: Send + Sync + 'static {
    /// The hash of `address`, the same for the address in any case.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn hash(&self, address: &EmailAddress) -> String;
}
