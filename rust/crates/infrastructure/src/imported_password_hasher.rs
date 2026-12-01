//! The application's password hasher: today's hashes, and the old site's kept safe until their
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
//! were tried the ordinary way first, which would let anyone holding the old site's database sign in
//! to every account in it without working out a password.
//!
//! An imported hash whose password matches should be made again, and whoever keeps it does so, so
//! the old way empties out as readers sign in.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_domain::refused::Refused;

use crate::argon2_password_hasher::Argon2PasswordHasher;
use crate::argon2id::Argon2id;
use crate::old_site_password_hasher::{OldHash, OldSitePasswordHasher, is_old_salt};

/// How an imported hash begins: then the account's salt, then the argon2id hash of the old hash,
/// which begins with a `$` of its own. Nothing made today begins this way.
pub const IMPORTED: &str = "$old-site$";

const SALT_LENGTH: usize = 24;

/// The application's hasher.
#[derive(Debug)]
pub struct ImportedPasswordHasher {
    argon2: Arc<Argon2id>,
    today: Argon2PasswordHasher,
    old_site: Option<Arc<OldSitePasswordHasher>>,
}

impl ImportedPasswordHasher {
    /// A hasher checking with `argon2`, and with `old_site` for imported hashes. Without the old
    /// site's hasher, its site-wide salt not set, an imported hash matches nothing and importing one
    /// is refused; everything made today works either way.
    #[must_use]
    pub fn new(argon2: Arc<Argon2id>, old_site: Option<Arc<OldSitePasswordHasher>>) -> Self {
        Self {
            today: Argon2PasswordHasher::over(Arc::clone(&argon2)),
            argon2,
            old_site,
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

    /// `kept`, as the old site kept it, hashed again and marked as imported.
    ///
    /// # Errors
    ///
    /// `OldSitePassword.SaltMissing` without the old site's hasher, `OldSitePassword.Unreadable` for
    /// anything the old site could not have kept, or argon2's own failure.
    pub async fn import(&self, kept: &str) -> Result<String, Failure> {
        let old_site = self.old_site.as_ref().ok_or_else(|| {
            Refused::new("OldSitePassword.SaltMissing", "OldSitePassword.SaltMissing")
        })?;
        let OldHash { salt, hash } = old_site.read(kept)?;
        Ok(format!(
            "{IMPORTED}{salt}{}",
            self.argon2.hash(&hash).await?
        ))
    }

    // The password as the reader typed it, through the old hasher, and the result checked against
    // the argon2id hash of what the old site kept. No accent is taken any differently first: the old
    // site took none.
    async fn check_imported(&self, password: &str, hash: &str) -> Result<PasswordCheck, Failure> {
        let marked = &hash[IMPORTED.len()..];
        let salt = marked.get(..SALT_LENGTH).unwrap_or_default();
        let wrapped = marked.get(SALT_LENGTH..).unwrap_or_default();
        let old_site = self.old_site.as_ref().filter(|_| is_old_salt(salt));
        let Some(old_site) = old_site else {
            return Ok(PasswordCheck {
                matches: self.argon2.spend(password).await?,
                remake: false,
            });
        };
        let matches = self
            .argon2
            .verify(wrapped, &old_site.hash_of(password, salt))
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
