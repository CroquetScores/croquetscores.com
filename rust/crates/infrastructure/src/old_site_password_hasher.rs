//! Checking a password the way the old site did, for the accounts brought over from it, and nothing
//! more: it is used only to check a password against a hash imported from the old site, and goes
//! when none are left.
//!
//! The old site hashed a password with SHA-1, over the account's own salt followed by the password
//! with a salt shared by the whole site added to its end, the password written as UTF-16 with the low
//! byte first. The account's salt is sixteen random bytes. It kept the two together in one string of
//! 52 characters: the first 4 characters of the salt in base64, then the 28 of the hash, then the
//! other 20 of the salt. The old site did nothing to a password before hashing it, so neither does
//! this.

use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use croquetscores_domain::refused::Refused;
use sha1::{Digest, Sha1};

/// An old hash as the old site kept it, taken apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldHash {
    /// The account's salt, in base64.
    pub salt: String,
    /// The hash, in base64.
    pub hash: String,
}

fn is_base64(text: &str) -> bool {
    text.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/')
}

/// Whether `salt` is shaped as the old site's salts are: sixteen bytes in base64.
#[must_use]
pub fn is_old_salt(salt: &str) -> bool {
    salt.len() == 24 && salt.ends_with("==") && is_base64(&salt[..22])
}

fn is_old_hash(hash: &str) -> bool {
    hash.len() == 28 && hash.ends_with('=') && is_base64(&hash[..27])
}

// Compared a byte at a time to the end whatever it finds, so that how long the comparing takes says
// nothing of how much of a guess was right.
fn same(one: &[u8], other: &[u8]) -> bool {
    one.len() == other.len()
        && one
            .iter()
            .zip(other)
            .fold(0, |differ, (a, b)| differ | (a ^ b))
            == 0
}

/// The old site's hasher, with its site-wide salt, counting the passwords put through it.
#[derive(Debug)]
pub struct OldSitePasswordHasher {
    site_salt: String,
    asked: AtomicUsize,
}

impl OldSitePasswordHasher {
    /// The old site's hasher with the site-wide salt `site_salt`, a setting like any other secret.
    ///
    /// # Errors
    ///
    /// `OldSitePassword.SaltMissing` when there is none, or it is only spaces: every hash the old
    /// site made has it in, and none could be checked without it.
    pub fn new(site_salt: Option<&str>) -> Result<Self, Refused> {
        match site_salt {
            Some(salt) if !salt.trim().is_empty() => Ok(Self {
                site_salt: salt.to_owned(),
                asked: AtomicUsize::new(0),
            }),
            _ => Err(Refused::new(
                "OldSitePassword.SaltMissing",
                "OldSitePassword.SaltMissing",
            )),
        }
    }

    /// `kept`, as the old site kept it, taken apart into its salt and its hash.
    ///
    /// # Errors
    ///
    /// `OldSitePassword.Unreadable` for anything the old site could not have kept.
    pub fn read(&self, kept: &str) -> Result<OldHash, Refused> {
        let unreadable =
            || Refused::new("OldSitePassword.Unreadable", "OldSitePassword.Unreadable");
        if kept.len() != 52 || !kept.is_ascii() {
            return Err(unreadable());
        }
        let salt = format!("{}{}", &kept[..4], &kept[32..]);
        let hash = kept[4..32].to_owned();
        if !is_old_salt(&salt) || !is_old_hash(&hash) {
            return Err(unreadable());
        }
        Ok(OldHash { salt, hash })
    }

    /// The hash the old site would have made of `password` with the account's `salt`, in base64.
    #[must_use]
    pub fn hash_of(&self, password: &str, salt: &str) -> String {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let mut sha1 = Sha1::new();
        // A salt that is not base64 is not the old site's, and adds nothing, so the hash made is
        // one nothing matches.
        sha1.update(STANDARD.decode(salt).unwrap_or_default());
        let salted = format!("{password}{}", self.site_salt);
        for unit in salted.encode_utf16() {
            sha1.update(unit.to_le_bytes());
        }
        STANDARD.encode(sha1.finalize())
    }

    /// Whether `password` is the one the old site hashed as `kept`.
    ///
    /// # Errors
    ///
    /// `OldSitePassword.Unreadable` for anything the old site could not have kept.
    pub fn check(&self, password: &str, kept: &str) -> Result<bool, Refused> {
        let OldHash { salt, hash } = self.read(kept)?;
        Ok(same(
            self.hash_of(password, &salt).as_bytes(),
            hash.as_bytes(),
        ))
    }

    /// How many passwords have been put through it.
    #[must_use]
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::Relaxed)
    }
}
