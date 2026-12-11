//! Each account's own key, kept encrypted with the site's key, and what is kept with it.
//!
//! An account's name, email address and Google account are personal, and kept for as long as its
//! events are, which is for good. So they are kept encrypted with a key of the account's own, made
//! when it is registered, and the key is kept in a table of its own, encrypted in turn with the
//! site's key. Anyone who takes the database without the site's key takes nothing they can read.
//!
//! The encryption is AES-256-GCM, written as the TypeScript site writes it: `v1.`, then base64 of the
//! nonce, the tag and the encrypted text, in that order, bound to the account it is for. The table
//! keeps a mark of the site's key alongside, a keyed hash of a fixed text, so that a store opened
//! with another site's key is refused as that rather than finding every account tampered with.

use std::sync::Arc;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

const VERSION: &str = "v1";
const NONCE_BYTES: usize = 12;
const TAG_BYTES: usize = 16;
const MARKED: &str = "croquet-scores:account-keys";
const SITE: &str = "croquet-scores:site";

type Key = [u8; 32];

/// The mark of `site_key`: says which site's key the account keys were kept with, and nothing of
/// the key itself.
///
/// # Panics
///
/// Never in practice: an HMAC takes a key of any length.
#[must_use]
pub fn site_key_mark_of(site_key: &str) -> String {
    let key = Sha256::digest(site_key.as_bytes());
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&key).expect("an HMAC takes any key");
    mac.update(MARKED.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn refused(code: &'static str, message: impl Into<String>) -> Refused {
    Refused::new(code, message)
}

fn random<const N: usize>() -> Result<[u8; N], Failure> {
    let mut bytes = [0_u8; N];
    getrandom::fill(&mut bytes).map_err(|failure| format!("no randomness to be had: {failure}"))?;
    Ok(bytes)
}

// `plain`, encrypted with `key` and bound to `bound_to`: the nonce, the tag, then the text.
fn seal(key: &Key, plain: &[u8], bound_to: &str) -> Result<Vec<u8>, Failure> {
    let nonce: [u8; NONCE_BYTES] = random()?;
    let cipher = Aes256Gcm::new_from_slice(key).expect("a key of 32 bytes");
    let mut sealed = cipher
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: plain,
                aad: bound_to.as_bytes(),
            },
        )
        .map_err(|_| "the text could not be encrypted")?;
    // The library puts the tag after the text, where the TypeScript site puts it before.
    let tag = sealed.split_off(sealed.len() - TAG_BYTES);
    Ok([nonce.as_slice(), &tag, &sealed].concat())
}

// What `seal` kept, opened, or nothing where it was changed, or is not bound to `bound_to`, or the
// key is not the one.
fn open(key: &Key, kept: &[u8], bound_to: &str) -> Option<Vec<u8>> {
    if kept.len() < NONCE_BYTES + TAG_BYTES {
        return None;
    }
    let (nonce, rest) = kept.split_at(NONCE_BYTES);
    let (tag, text) = rest.split_at(TAG_BYTES);
    let nonce: [u8; NONCE_BYTES] = nonce.try_into().ok()?;
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher
        .decrypt(
            &Nonce::from(nonce),
            Payload {
                msg: &[text, tag].concat(),
                aad: bound_to.as_bytes(),
            },
        )
        .ok()
}

fn written(sealed: &[u8]) -> String {
    format!("{VERSION}.{}", STANDARD.encode(sealed))
}

fn read(kept: &str) -> Option<Vec<u8>> {
    let (version, body) = kept.split_once('.')?;
    if version != VERSION || body.contains('.') {
        return None;
    }
    STANDARD.decode(body).ok()
}

/// An account's key, opened once for everything it seals and opens, or none for an account that has
/// no key.
#[derive(Debug, Clone)]
pub struct OpenedKey {
    account: String,
    key: Option<Key>,
}

impl OpenedKey {
    /// `text`, encrypted with the account's key.
    ///
    /// # Errors
    ///
    /// The account having no key, which is a mistake in whatever asked, or no randomness to make a
    /// nonce from.
    ///
    /// # Panics
    ///
    /// Never in practice: a key is the 32 bytes AES-256 takes.
    pub fn encrypt(&self, text: &str) -> Result<String, Failure> {
        let key = self
            .key
            .as_ref()
            .ok_or_else(|| format!("{} has no key to encrypt with.", self.account))?;
        Ok(written(&seal(key, text.as_bytes(), &self.account)?))
    }

    /// What was kept as `kept` for the account, or nothing for an account with no key.
    ///
    /// # Errors
    ///
    /// `AccountKeys.Tampered` where it cannot be read with the account's key: it has been changed,
    /// or is not its own.
    pub fn decrypt(&self, kept: &str) -> Result<Option<String>, Refused> {
        self.key
            .as_ref()
            .map(|key| decrypt_with(key, &self.account, kept))
            .transpose()
    }
}

fn decrypt_with(key: &Key, account: &str, kept: &str) -> Result<String, Refused> {
    read(kept)
        .and_then(|sealed| open(key, &sealed, account))
        .and_then(|plain| String::from_utf8(plain).ok())
        .ok_or_else(|| {
            refused(
                "AccountKeys.Tampered",
                format!("What is kept for {account} cannot be read with its key: it has been changed, or is not its own."),
            )
        })
}

struct Row_ {
    key: Key,
    forgotten: bool,
}

/// The account keys, on the connection of the request being served.
pub struct AccountKeys {
    unit_of_work: Arc<UnitOfWork>,
    site_key: Key,
    mark: String,
}

impl std::fmt::Debug for AccountKeys {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AccountKeys")
            .finish_non_exhaustive()
    }
}

impl AccountKeys {
    /// The account keys, kept with `site_key`, the setting `ACCOUNT_ENCRYPTION_KEY`.
    ///
    /// # Errors
    ///
    /// `AccountKeys.SiteKeyMissing` when there is none, or it is only spaces.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length.
    pub fn new(unit_of_work: Arc<UnitOfWork>, site_key: Option<&str>) -> Result<Self, Refused> {
        let site_key = site_key
            .filter(|key| !key.trim().is_empty())
            .ok_or_else(|| {
                refused(
                    "AccountKeys.SiteKeyMissing",
                    "There is no site's key, ACCOUNT_ENCRYPTION_KEY, to keep account keys with.",
                )
            })?;
        Ok(Self {
            unit_of_work,
            site_key: Sha256::digest(site_key.as_bytes()).into(),
            mark: site_key_mark_of(site_key),
        })
    }

    /// Makes `account` a key of its own, and keeps it.
    ///
    /// # Errors
    ///
    /// The database's failure, or no randomness to make the key from.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and a key
    /// is the 32 bytes AES-256 takes.
    // Refused where the account already has one, by the table's key: an id is never given a second
    // key, nor a new account an old one. Whether that is a race or a key left behind is the store's
    // to say, since only it knows what the stream holds.
    pub async fn make_for(&self, account: &str) -> Result<(), Failure> {
        let key: Key = random()?;
        let sealed = seal(&self.site_key, &key, account)?;
        sqlx::query(
            "insert into account_keys (account_id, key, site_key_mark) values ($1, $2, $3)",
        )
        .bind(account)
        .bind(sealed)
        .bind(&self.mark)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    /// Makes `account` a key where it has none.
    ///
    /// # Errors
    ///
    /// As [`Self::make_for`], or as reading the key it has.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and a key
    /// is the 32 bytes AES-256 takes.
    pub async fn ensure_for(&self, account: &str) -> Result<(), Failure> {
        if self.row_of(account).await?.is_none() {
            self.make_for(account).await?;
        }
        Ok(())
    }

    /// `text`, encrypted with `account`'s key.
    ///
    /// # Errors
    ///
    /// The account having no key, which is a mistake in whatever asked, or reading its key failing.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and a key
    /// is the 32 bytes AES-256 takes.
    pub async fn encrypt(&self, account: &str, text: &str) -> Result<String, Failure> {
        let row = self
            .row_of(account)
            .await?
            .ok_or_else(|| format!("{account} has no key to encrypt with."))?;
        Ok(written(&seal(&row.key, text.as_bytes(), account)?))
    }

    /// What was kept as `kept` for `account`, or nothing for an account with no key.
    ///
    /// # Errors
    ///
    /// `AccountKeys.Tampered`, `AccountKeys.WrongSiteKey`, or the database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn decrypt(&self, account: &str, kept: &str) -> Result<Option<String>, Failure> {
        Ok(self.opened_key(account).await?.decrypt(kept)?)
    }

    /// `account`'s key, read once for everything it seals and opens.
    ///
    /// # Errors
    ///
    /// `AccountKeys.WrongSiteKey`, `AccountKeys.Tampered`, or the database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn opened_key(&self, account: &str) -> Result<OpenedKey, Failure> {
        Ok(OpenedKey {
            account: account.to_owned(),
            key: self.row_of(account).await?.map(|row| row.key),
        })
    }

    /// Whether `account` has a key and is not forgotten.
    ///
    /// # Errors
    ///
    /// As reading its key.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn is_in_use(&self, account: &str) -> Result<bool, Failure> {
        Ok(self
            .row_of(account)
            .await?
            .is_some_and(|row| !row.forgotten))
    }

    /// `text` encrypted with `account`'s key, or nothing where it has none or is forgotten.
    ///
    /// # Errors
    ///
    /// As reading its key.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and a key
    /// is the 32 bytes AES-256 takes.
    pub async fn encrypt_if_in_use(
        &self,
        account: &str,
        text: &str,
    ) -> Result<Option<String>, Failure> {
        match self.row_of(account).await? {
            Some(row) if !row.forgotten => {
                Ok(Some(written(&seal(&row.key, text.as_bytes(), account)?)))
            }
            _ => Ok(None),
        }
    }

    /// What was kept as `kept` for `account`, or nothing where it has no key or is forgotten.
    ///
    /// # Errors
    ///
    /// `AccountKeys.Tampered`, or as reading its key.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn decrypt_if_in_use(
        &self,
        account: &str,
        kept: &str,
    ) -> Result<Option<String>, Failure> {
        match self.row_of(account).await? {
            Some(row) if !row.forgotten => Ok(Some(decrypt_with(&row.key, account, kept)?)),
            _ => Ok(None),
        }
    }

    /// `text`, encrypted with the site's key, for what is kept with no account to belong to.
    ///
    /// # Errors
    ///
    /// No randomness to make a nonce from.
    ///
    /// # Panics
    ///
    /// Never in practice: a key is the 32 bytes AES-256 takes.
    pub fn encrypt_for_site(&self, text: &str) -> Result<String, Failure> {
        Ok(written(&seal(&self.site_key, text.as_bytes(), SITE)?))
    }

    /// What [`Self::encrypt_for_site`] kept as `kept`.
    ///
    /// # Errors
    ///
    /// `AccountKeys.Tampered` where it cannot be read with the site's key.
    pub fn decrypt_for_site(&self, kept: &str) -> Result<String, Refused> {
        read(kept)
            .and_then(|sealed| open(&self.site_key, &sealed, SITE))
            .and_then(|plain| String::from_utf8(plain).ok())
            .ok_or_else(|| {
                refused(
                    "AccountKeys.Tampered",
                    "What was kept with the site's key cannot be read with it.",
                )
            })
    }

    /// Marks `account`'s key as forgotten. The key is kept: the account's events, rewritten, still
    /// read back with it.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn forget(&self, account: &str) -> Result<(), Failure> {
        sqlx::query("update account_keys set forgotten = true where account_id = $1")
            .bind(account)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Keeps every account key, and every email queued with no account, with `new_site_key` from now
    /// on, rewriting none of the events.
    ///
    /// # Errors
    ///
    /// `AccountKeys.SiteKeyMissing` for no new key, as reading the keys, or the database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; a key is
    /// the 32 bytes AES-256 takes; and an HMAC takes a key of any length.
    pub async fn change_site_key(&self, new_site_key: &str) -> Result<(), Failure> {
        let next = Self::new(Arc::clone(&self.unit_of_work), Some(new_site_key))?;
        let rows = sqlx::query("select account_id, key, site_key_mark from account_keys")
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        for row in rows {
            let account: String = row.try_get("account_id")?;
            let key = self.unwrap(
                &account,
                &row.try_get::<Vec<u8>, _>("key")?,
                &row.try_get::<String, _>("site_key_mark")?,
            )?;
            sqlx::query(
                "update account_keys set key = $2, site_key_mark = $3 where account_id = $1",
            )
            .bind(&account)
            .bind(seal(&next.site_key, &key, &account)?)
            .bind(&next.mark)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        }
        let emails = sqlx::query("select id, sealed from email_queue where account_id is null")
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        for email in emails {
            let id: String = email.try_get("id")?;
            let sealed: String = email.try_get("sealed")?;
            let resealed = next.encrypt_for_site(&self.decrypt_for_site(&sealed)?)?;
            sqlx::query("update email_queue set sealed = $2 where id = $1")
                .bind(id)
                .bind(resealed)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        }
        Ok(())
    }

    async fn row_of(&self, account: &str) -> Result<Option<Row_>, Failure> {
        let row = sqlx::query(
            "select key, site_key_mark, forgotten from account_keys where account_id = $1",
        )
        .bind(account)
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let key = self.unwrap(
            account,
            &row.try_get::<Vec<u8>, _>("key")?,
            &row.try_get::<String, _>("site_key_mark")?,
        )?;
        Ok(Some(Row_ {
            key,
            forgotten: row.try_get("forgotten")?,
        }))
    }

    fn unwrap(&self, account: &str, sealed: &[u8], mark: &str) -> Result<Key, Refused> {
        if mark != self.mark {
            return Err(refused(
                "AccountKeys.WrongSiteKey",
                "The account keys were kept with another site's key than this one.",
            ));
        }
        open(&self.site_key, sealed, account)
            .and_then(|key| Key::try_from(key.as_slice()).ok())
            .ok_or_else(|| {
                refused(
                    "AccountKeys.Tampered",
                    format!("The key kept for {account} has been changed, or is not its own."),
                )
            })
    }
}
