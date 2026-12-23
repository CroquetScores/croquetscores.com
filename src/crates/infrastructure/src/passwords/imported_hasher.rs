//! The application's password hasher: today's hashes, and imported ones kept safe until their
//! passwords are known.
//!
//! An old hash is never kept as it is. It is imported by hashing it again with argon2id at today's
//! cost, and marked, with the account's salt beside it; the salt is no secret, and a password cannot
//! be put through the old hasher without it. From the moment of the import a guess costs what it
//! costs against any other hash.
//!
//! The mark says which way a hash is checked, and it is checked that way only. So a wrong password
//! costs one check whether its account was imported or not, and nobody can tell which by timing the
//! answer; and the old hash typed in as a password does not match, as it would if an imported hash
//! were tried the ordinary way first, which would let anyone holding an imported database sign in
//! to every account in it without working out a password.
//!
//! An imported hash whose password matches should be made again, and whoever keeps it does so, so
//! the old way empties out as readers sign in.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_domain::refused::Refused;

use crate::passwords::argon2_hasher::Argon2PasswordHasher;
use crate::passwords::argon2id::Argon2id;
use crate::passwords::sha1_hasher::{OldHash, Sha1PasswordHasher, is_old_salt};

/// How an imported hash begins: then the account's salt, then the argon2id hash of the old hash,
/// which begins with a `$` of its own. Nothing made today begins this way.
pub const IMPORTED: &str = "$old-site$";

const SALT_LENGTH: usize = 24;

/// The application's hasher.
#[derive(Debug)]
pub struct ImportedPasswordHasher {
    argon2: Arc<Argon2id>,
    today: Argon2PasswordHasher,
    sha1: Option<Arc<Sha1PasswordHasher>>,
}

impl ImportedPasswordHasher {
    /// A hasher checking with `argon2`, and with `sha1` for imported hashes. Without the
    /// SHA-1 hasher, its site-wide salt not set, an imported hash matches nothing and
    /// importing one is refused; everything made today works either way.
    #[must_use]
    pub fn new(argon2: Arc<Argon2id>, sha1: Option<Arc<Sha1PasswordHasher>>) -> Self {
        Self {
            today: Argon2PasswordHasher::over(Arc::clone(&argon2)),
            argon2,
            sha1,
        }
    }

    /// Makes ready what checking against no hash checks against, as today's hasher does.
    ///
    /// # Errors
    ///
    /// Argon2's own failure, or the hashing thread's.
    pub async fn prepare(&self) -> Result<(), Failure> {
        self.today.prepare().await
    }

    /// `kept`, hashed again and marked as imported.
    ///
    /// # Errors
    ///
    /// `Sha1Password.SaltMissing` without the SHA-1 hasher, `Sha1Password.Unreadable` for
    /// anything the import could not have kept, or argon2's own failure.
    pub async fn import(&self, kept: &str) -> Result<String, Failure> {
        let sha1 = self
            .sha1
            .as_ref()
            .ok_or_else(|| Refused::new("Sha1Password.SaltMissing", "Sha1Password.SaltMissing"))?;
        let OldHash { salt, hash } = sha1.read(kept)?;
        Ok(format!(
            "{IMPORTED}{salt}{}",
            self.argon2.hash(&hash).await?
        ))
    }

    // The password as the reader typed it, through the old hasher, and the result checked against
    // the argon2id hash of what was imported. No accent is taken any differently first: the sites
    // the import came from took none.
    async fn check_imported(&self, password: &str, hash: &str) -> Result<PasswordCheck, Failure> {
        let marked = &hash[IMPORTED.len()..];
        let salt = marked.get(..SALT_LENGTH).unwrap_or_default();
        let wrapped = marked.get(SALT_LENGTH..).unwrap_or_default();
        let sha1 = self.sha1.as_ref().filter(|_| is_old_salt(salt));
        let Some(sha1) = sha1 else {
            return Ok(PasswordCheck {
                matches: self.argon2.spend(password).await?,
                remake: false,
            });
        };
        let matches = self
            .argon2
            .verify(wrapped, &sha1.hash_of(password, salt))
            .await?;
        Ok(PasswordCheck {
            matches,
            remake: matches,
        })
    }
}

#[async_trait]
impl PasswordHasher for ImportedPasswordHasher {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.today.hash(password).await
    }

    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        match hash {
            Some(hash) if hash.starts_with(IMPORTED) => self.check_imported(password, hash).await,
            _ => self.today.check(password, hash).await,
        }
    }
}
