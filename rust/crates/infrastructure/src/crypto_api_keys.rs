//! Keys of 32 random bytes, 256 bits, written so that they can go in a header unchanged, and hashed
//! with SHA-256, as the TypeScript site makes and hashes them, so that each finds the keys the other
//! made. The prefix tells whoever finds one in a log or a repository whose it is, so that it can be
//! revoked.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::api_keys::{ApiKeys, MadeApiKey};
use sha2::{Digest, Sha256};

/// What a key begins with.
pub const PREFIX: &str = "cs_";

/// The keys.
#[derive(Debug, Default)]
pub struct CryptoApiKeys;

impl ApiKeys for CryptoApiKeys {
    /// A new key, nothing else's, and its hash.
    ///
    /// # Panics
    ///
    /// Where the system has no random numbers to give.
    fn make(&self) -> MadeApiKey {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes).expect("the system's random numbers");
        let key = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
        let hash = self.hash(&key);
        MadeApiKey { key, hash }
    }

    fn hash(&self, key: &str) -> String {
        hex::encode(Sha256::digest(key.as_bytes()))
    }
}
