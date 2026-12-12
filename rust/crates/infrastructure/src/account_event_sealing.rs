//! What is personal in an account's events, kept encrypted with the account's own key, and read
//! back decrypted.
//!
//! An account is forgotten by rewriting its events, which is the one place a kept event is ever
//! changed: in the transaction that keeps the event recording it, the name, the email address, the
//! Google account and the labels of its API keys in that account's events are rewritten to what a
//! forgotten account is called, encrypted as before. The key is kept, so the account reads back as
//! the forgotten account its events now say it is.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::forgotten_account::{
    forgotten_api_key_label_of, forgotten_email_address_of, forgotten_google_subject_of,
    forgotten_name_of,
};
use croquetscores_domain::refused::Refused;
use serde_json::Value;
use sqlx::Row;

use crate::account_keys::{AccountKeys, OpenedKey};
use crate::event_registry::KeptEvent;
use crate::postgres_event_store::KeptEventSealing;
use crate::unit_of_work::UnitOfWork;

/// The kinds of account event that hold something personal, and the fields that hold it. A new
/// version of one of these is added here with its fields, or forgetting an account would leave them
/// in it.
pub const PERSONAL: &[(&str, &[&str])] = &[
    ("account-registered", &["emailAddress"]),
    ("account-brought-over", &["name", "emailAddress"]),
    ("account-email-address-confirmed", &["name"]),
    ("account-name-changed", &["name"]),
    ("account-email-address-change-asked", &["emailAddress"]),
    ("account-email-address-changed", &["emailAddress"]),
    ("account-google-account-linked", &["subject"]),
    ("account-api-key-created", &["label"]),
];

// The kinds an account begins with, as which its key is made.
const BEGINNINGS: &[&str] = &["account-registered", "account-brought-over"];

fn personal_in(kind: &str) -> Option<&'static [&'static str]> {
    PERSONAL
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, fields)| *fields)
}

fn forgotten(field: &str, account: &AccountId) -> String {
    match field {
        "name" => forgotten_name_of(account),
        "subject" => forgotten_google_subject_of(account),
        "label" => forgotten_api_key_label_of(account),
        _ => forgotten_email_address_of(account),
    }
}

fn account_of(stream: &str) -> Result<AccountId, Failure> {
    AccountId::from_str(stream).map_err(|failure| {
        Box::new(Refused::new(
            failure.code(),
            format!("{stream} is not an account's stream."),
        )) as Failure
    })
}

/// The sealing of the account events, with each account's key.
#[derive(Debug)]
pub struct AccountEventSealing {
    keys: Arc<AccountKeys>,
    unit_of_work: Arc<UnitOfWork>,
}

impl AccountEventSealing {
    /// Sealing with `keys`, on the connection `unit_of_work` gives the request being served.
    #[must_use]
    pub fn new(keys: Arc<AccountKeys>, unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { keys, unit_of_work }
    }

    // Every personal field of every one of the account's events rewritten to what a forgotten
    // account is called, those that already hold it left as they are, so that forgetting twice
    // writes nothing the second time. The queue's emails to it go too, since they would be sent to
    // an address nothing is kept of. Its key is kept, marked as forgotten.
    async fn rewrite(&self, account: &AccountId) -> Result<(), Failure> {
        let stream = account.value();
        self.keys.ensure_for(stream).await?;
        let key = self.keys.opened_key(stream).await?;
        let kinds: Vec<&str> = PERSONAL.iter().map(|(name, _)| *name).collect();
        let rows = sqlx::query(
            "select version, name, data from events
              where stream_id = $1 and name = any($2) order by version",
        )
        .bind(stream)
        .bind(&kinds)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut rewrote = false;
        for row in rows {
            let version: i32 = row.try_get("version")?;
            let name: String = row.try_get("name")?;
            let mut data: Value = row.try_get("data")?;
            let mut changed = false;
            for field in personal_in(&name).unwrap_or_default() {
                let Some(Value::String(kept)) = data.get(*field).cloned() else {
                    continue;
                };
                let replacement = forgotten(field, account);
                if holds(&key, &kept, &replacement) {
                    continue;
                }
                data[*field] = Value::String(key.encrypt(&replacement)?);
                changed = true;
            }
            if !changed {
                continue;
            }
            rewrote = true;
            sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
                .bind(stream)
                .bind(version)
                .bind(&data)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        }
        if rewrote {
            sqlx::query("delete from email_queue where account_id = $1")
                .bind(stream)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        }
        self.keys.forget(stream).await
    }
}

#[async_trait]
impl KeptEventSealing for AccountEventSealing {
    // An account forgotten in this append keeps nothing personal from it either: whatever the events
    // appended beside the forgetting say is kept as what a forgotten account is called, as the
    // events already kept are rewritten to.
    /// Every one of `kept`, events appended to `stream` together, as each is to be kept.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; a key is
    /// the 32 bytes AES-256 takes; and an account is read from the stream wherever its events are
    /// forgotten or hold something personal.
    async fn seal_all(
        &self,
        stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        // An append with nothing personal in it, beginning nothing and forgetting nothing, is kept
        // as it was written down, and no key is read for it.
        if !kept
            .iter()
            .any(|event| personal_in(&event.name).is_some() || event.name == "account-forgotten")
        {
            return Ok(kept);
        }
        if kept
            .iter()
            .any(|event| BEGINNINGS.contains(&event.name.as_str()))
        {
            self.keys.make_for(stream).await?;
        }
        let forgetting = kept.iter().any(|event| event.name == "account-forgotten");
        let account = if forgetting || kept.iter().any(|event| personal_in(&event.name).is_some()) {
            Some(account_of(stream)?)
        } else {
            None
        };
        if forgetting {
            self.rewrite(account.as_ref().expect("an account being forgotten"))
                .await?;
        }
        let key = self.keys.opened_key(stream).await?;
        let mut sealed = Vec::with_capacity(kept.len());
        for event in kept {
            let Some(fields) = personal_in(&event.name) else {
                sealed.push(event);
                continue;
            };
            let account = account
                .as_ref()
                .expect("an account whose events hold something personal");
            let mut data = event.data;
            for field in fields {
                if let Some(Value::String(said)) = data.get(*field).cloned() {
                    let kept = if forgetting {
                        forgotten(field, account)
                    } else {
                        said
                    };
                    data[*field] = Value::String(key.encrypt(&kept)?);
                }
            }
            sealed.push(KeptEvent {
                name: event.name,
                data,
            });
        }
        Ok(sealed)
    }

    // What cannot be decrypted because the account has no key is read as what a forgotten account
    // is called: there is nothing else it could say.
    /// Every one of `kept`, events of `stream` in the order they were kept, as they were written
    /// down.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn open_all(
        &self,
        stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        if !kept.iter().any(|event| personal_in(&event.name).is_some()) {
            return Ok(kept);
        }
        let account = account_of(stream)?;
        let key = self.keys.opened_key(stream).await?;
        kept.into_iter()
            .map(|event| {
                let Some(fields) = personal_in(&event.name) else {
                    return Ok(event);
                };
                let mut data = event.data;
                for field in fields {
                    if let Some(Value::String(said)) = data.get(*field).cloned() {
                        let read = key
                            .decrypt(&said)?
                            .unwrap_or_else(|| forgotten(field, &account));
                        data[*field] = Value::String(read);
                    }
                }
                Ok(KeptEvent {
                    name: event.name,
                    data,
                })
            })
            .collect()
    }
}

// Whether `kept` already says `replacement`. Something that cannot be read with the key does not,
// and is rewritten.
fn holds(key: &OpenedKey, kept: &str, replacement: &str) -> bool {
    key.decrypt(kept)
        .is_ok_and(|said| said.as_deref() == Some(replacement))
}
