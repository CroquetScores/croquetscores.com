//! The hasher for passwords made on this site: Argon2id at today's cost, with a password taken as
//! its reader meant it rather than as their keyboard spelled it. An accented letter can be typed as
//! one character or as a letter followed by an accent, and the two look the same to whoever typed
//! them, so both are put into the one form (NFC) before hashing and before checking. Nothing else
//! is changed: case, spaces and every other character count.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::password_hasher::{PasswordCheck, PasswordHasher};
use unicode_normalization::UnicodeNormalization;

use crate::passwords::argon2id::{Argon2id, below_today};

fn as_meant(password: &str) -> String {
    password.nfc().collect()
}

/// The password hasher of today's hashes.
#[derive(Debug, Default)]
pub struct Argon2PasswordHasher {
    argon2: Arc<Argon2id>,
}

impl Argon2PasswordHasher {
    /// A hasher over `argon2`, which it shares with whatever else checks with it.
    #[must_use]
    pub fn over(argon2: Arc<Argon2id>) -> Self {
        Self { argon2 }
    }

    /// Makes ready what checking against no hash checks against, so that the first such check
    /// takes no longer than any other. What starts the site calls this before it serves anybody.
    ///
    /// # Errors
    ///
    /// Argon2's own failure, or the hashing thread's.
    pub async fn prepare(&self) -> Result<(), Failure> {
        self.argon2.prepare().await
    }
}

#[async_trait]
impl PasswordHasher for Argon2PasswordHasher {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.argon2.hash(&as_meant(password)).await
    }

    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        let password = as_meant(password);
        let Some(hash) = hash else {
            return Ok(PasswordCheck {
                matches: self.argon2.spend(&password).await?,
                remake: false,
            });
        };
        let matches = self.argon2.verify(hash, &password).await?;
        Ok(PasswordCheck {
            matches,
            remake: matches && below_today(hash),
        })
    }
}
