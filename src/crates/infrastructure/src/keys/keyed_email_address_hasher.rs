//! The email address hasher: HMAC-SHA-256 of the address as it is compared, in lower case, with a
//! key of the site's, so that a table of hashes made in advance is no use against it, and the same
//! address in another case is the same hash.

use croquetscores_application::ports::email::email_address_hasher::EmailAddressHasher;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// The hasher, with the site's key for it.
pub struct KeyedEmailAddressHasher {
    key: String,
}

impl std::fmt::Debug for KeyedEmailAddressHasher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KeyedEmailAddressHasher")
            .finish_non_exhaustive()
    }
}

impl KeyedEmailAddressHasher {
    /// A hasher with `key`.
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
        }
    }
}

impl EmailAddressHasher for KeyedEmailAddressHasher {
    /// The hash of `address`, the same for the address in any case.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length.
    fn hash(&self, address: &EmailAddress) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(self.key.as_bytes())
            .expect("an HMAC takes any key");
        mac.update(address.comparable().as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}
