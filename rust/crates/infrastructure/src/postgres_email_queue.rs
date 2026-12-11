//! The email queue, kept in Postgres in the transaction of the command that queues each email, and
//! sent from by whatever sends what is due, each email in a transaction of its own.
//!
//! What an email says, its address, its link and whatever else fills it, is personal, so it is kept
//! sealed: with its account's key where it has an account, so that forgetting the account forgets
//! it too, and with the site's key where it has none. An email to an account that is forgotten, or
//! has no key, is not queued, and one whose account is forgotten while it waits is not sent.
//!
//! An email that cannot be sent is tried again, after a minute, then four, then sixteen, up to six
//! tries, and then given up and kept a while to be looked into. One whose link would have stopped
//! working by the time it went is given up rather than sent.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::email_writer::{EmailToWrite, EmailWriter};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::account_keys::AccountKeys;
use crate::unit_of_work::UnitOfWork;

const MOST_TRIES: i32 = 6;
const A_MINUTE: i64 = 60_000;
/// How long an email given up is kept, to be looked into, before it is taken out.
const KEPT_WHEN_GIVEN_UP: i64 = 30 * 24 * 60 * A_MINUTE;

// How long to wait before trying again, after `tries` tries.
fn wait_after(tries: i32) -> i64 {
    A_MINUTE * 4_i64.pow(u32::try_from(tries - 1).unwrap_or(0))
}

/// An email as the queue holds it, opened where it can be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedEmail {
    /// Its kind.
    pub kind: String,
    /// The language it is to be written in.
    pub language: String,
    /// Its address, or nothing where it cannot be opened.
    pub to: Option<String>,
    /// The website it is sent for, by its host, or nothing where it cannot be opened.
    pub website: Option<String>,
    /// The link it carries, where it carries one and can be opened.
    pub link: Option<String>,
    /// What fills it, where it can be opened.
    pub fill: Option<BTreeMap<String, String>>,
    /// When its link stops working.
    pub link_works_until: Option<ReadOnlyDate>,
    /// Where a reply goes.
    pub reply_to: Option<String>,
    /// How many times sending it has been tried.
    pub tries: i32,
    /// When it is next to be sent.
    pub due_at: ReadOnlyDate,
    /// When sending it was last tried.
    pub last_tried_at: Option<ReadOnlyDate>,
    /// Whether it has been given up.
    pub given_up: bool,
}

// What is sealed of an email.
struct Sealed {
    to: String,
    website: String,
    fill: BTreeMap<String, String>,
    reply_to: Option<String>,
}

// The columns read of a row, its moments as milliseconds. A macro rather than a constant, so that the
// queries it is joined into are still written whole when the code is compiled.
macro_rules! columns {
    () => {
        "id, account_id, kind, language, sealed,
         (extract(epoch from link_works_until) * 1000)::bigint as link_works_until,
         (extract(epoch from due_at) * 1000)::bigint as due_at,
         tries,
         (extract(epoch from last_tried_at) * 1000)::bigint as last_tried_at,
         given_up_at is not null as given_up"
    };
}

fn moment(milliseconds: Option<i64>) -> Option<ReadOnlyDate> {
    milliseconds.and_then(|milliseconds| ReadOnlyDate::from_millis(milliseconds).ok())
}

/// The queue.
pub struct PostgresEmailQueue {
    unit_of_work: Arc<UnitOfWork>,
    keys: Arc<AccountKeys>,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
    from: String,
}

impl std::fmt::Debug for PostgresEmailQueue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PostgresEmailQueue")
            .finish_non_exhaustive()
    }
}

impl PostgresEmailQueue {
    /// The queue, sealing with `keys`, writing with `writer` and sending with `sender`, from `from`.
    #[must_use]
    pub fn new(
        unit_of_work: Arc<UnitOfWork>,
        keys: Arc<AccountKeys>,
        writer: Arc<dyn EmailWriter>,
        sender: Arc<dyn EmailSender>,
        from: &str,
    ) -> Self {
        Self {
            unit_of_work,
            keys,
            writer,
            sender,
            from: from.to_owned(),
        }
    }

    /// Sends every email due by `at`, each in a transaction of its own, so that one that fails is
    /// tried again and the rest still go; and first takes out what was given up long enough ago.
    ///
    /// # Errors
    ///
    /// The database's failure, or a failure that is not the email's own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn send_due(&self, at: ReadOnlyDate) -> Result<(), Failure> {
        let oldest = at.to_millis() - KEPT_WHEN_GIVEN_UP;
        self.unit_of_work
            .in_transaction(|| async {
                sqlx::query(
                    "delete from email_queue where given_up_at <= to_timestamp($1 / 1000.0)",
                )
                .bind(oldest)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
                Ok(())
            })
            .await?;
        while self
            .unit_of_work
            .in_transaction(|| self.send_one(at))
            .await?
        {}
        Ok(())
    }

    /// Every email in the queue, in the order it will be sent, opened where it can be.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn emails(&self) -> Result<Vec<QueuedEmail>, Failure> {
        let rows = sqlx::query(concat!(
            "select ",
            columns!(),
            " from email_queue order by due_at, queued"
        ))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut emails = Vec::with_capacity(rows.len());
        for row in rows {
            let sealed = match self.open(&row).await {
                Ok(sealed) => sealed,
                // Listed unopened where it cannot be opened, for whatever reason, the wrong site's
                // key among them: listing is for looking into the queue, and says what it can.
                Err(failure) if cannot_be_opened(&failure) => None,
                Err(failure) => return Err(failure),
            };
            emails.push(QueuedEmail {
                kind: row.try_get("kind")?,
                language: row.try_get("language")?,
                to: sealed.as_ref().map(|sealed| sealed.to.clone()),
                website: sealed.as_ref().map(|sealed| sealed.website.clone()),
                link: sealed
                    .as_ref()
                    .and_then(|sealed| sealed.fill.get("link").cloned()),
                fill: sealed.as_ref().map(|sealed| sealed.fill.clone()),
                link_works_until: moment(row.try_get("link_works_until")?),
                reply_to: sealed.and_then(|sealed| sealed.reply_to),
                tries: row.try_get("tries")?,
                due_at: moment(row.try_get("due_at")?)
                    .ok_or("a queued email with no moment due")?,
                last_tried_at: moment(row.try_get("last_tried_at")?),
                given_up: row.try_get("given_up")?,
            });
        }
        Ok(emails)
    }

    // Sends the first email due, and says whether there was one.
    async fn send_one(&self, at: ReadOnlyDate) -> Result<bool, Failure> {
        let row = sqlx::query(concat!(
            "select ",
            columns!(),
            " from email_queue
              where given_up_at is null and due_at <= to_timestamp($1 / 1000.0)
              order by due_at, queued
              limit 1
              for update skip locked"
        ))
        .bind(at.to_millis())
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        let Some(row) = row else {
            return Ok(false);
        };
        let id: String = row.try_get("id")?;

        let sealed = match self.open(&row).await {
            Ok(sealed) => sealed,
            Err(failure) if is_unreadable(&failure) => {
                self.failed(&row, at).await?;
                return Ok(true);
            }
            Err(failure) => return Err(failure),
        };
        // Its account forgotten, or without a key: there is nobody to send it to.
        let Some(sealed) = sealed else {
            self.take_out(&id).await?;
            return Ok(true);
        };
        let link_works_until: Option<i64> = row.try_get("link_works_until")?;
        if link_works_until.is_some_and(|until| at.to_millis() > until) {
            sqlx::query(
                "update email_queue set given_up_at = to_timestamp($2 / 1000.0) where id = $1",
            )
            .bind(&id)
            .bind(at.to_millis())
            .execute(self.unit_of_work.connection()?.get())
            .await?;
            return Ok(true);
        }

        // Read before sending, so that failing to read them is the queue's failure and not counted
        // as the email's.
        let kind: String = row.try_get("kind")?;
        let language: String = row.try_get("language")?;
        let sent = async {
            let written = self.writer.write(&EmailToWrite {
                kind,
                language,
                website: sealed.website.clone(),
                fill: sealed.fill.clone(),
            })?;
            self.sender
                .send(
                    OutgoingEmail {
                        to: sealed.to.clone(),
                        from: self.from.clone(),
                        reply_to: sealed.reply_to.clone(),
                        subject: written.subject,
                        body: written.body,
                    },
                    at,
                )
                .await
        }
        .await;
        if sent.is_err() {
            self.failed(&row, at).await?;
            return Ok(true);
        }
        self.take_out(&id).await?;
        Ok(true)
    }

    async fn take_out(&self, id: &str) -> Result<(), Failure> {
        sqlx::query("delete from email_queue where id = $1")
            .bind(id)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    async fn failed(&self, row: &PgRow, at: ReadOnlyDate) -> Result<(), Failure> {
        let tries: i32 = row.try_get::<i32, _>("tries")? + 1;
        let given_up = (tries >= MOST_TRIES).then(|| at.to_millis());
        sqlx::query(
            "update email_queue
                set tries = $2,
                    last_tried_at = to_timestamp($3 / 1000.0),
                    due_at = to_timestamp($4 / 1000.0),
                    given_up_at = to_timestamp($5 / 1000.0)
              where id = $1",
        )
        .bind(row.try_get::<String, _>("id")?)
        .bind(tries)
        .bind(at.to_millis())
        .bind(at.to_millis() + wait_after(tries))
        .bind(given_up)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    // What the row seals, or nothing where its account is forgotten or has no key.
    async fn open(&self, row: &PgRow) -> Result<Option<Sealed>, Failure> {
        let account: Option<String> = row.try_get("account_id")?;
        let kept: String = row.try_get("sealed")?;
        let opened = match account {
            None => Some(self.keys.decrypt_for_site(&kept)?),
            Some(account) => self.keys.decrypt_if_in_use(&account, &kept).await?,
        };
        let Some(opened) = opened else {
            return Ok(None);
        };
        let said: Value = serde_json::from_str(&opened).map_err(|_| unreadable())?;
        let text = |key: &str| said.get(key).and_then(Value::as_str).map(str::to_owned);
        let fill = said
            .get("fill")
            .and_then(Value::as_object)
            .map(|fill| {
                fill.iter()
                    .filter_map(|(name, value)| {
                        value.as_str().map(|value| (name.clone(), value.to_owned()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Some(Sealed {
            to: text("to").ok_or_else(unreadable)?,
            // An email kept before emails said which website they were from is the site's own.
            website: text("website").unwrap_or_else(|| Website::CroquetScores.host().to_owned()),
            fill,
            reply_to: text("replyTo"),
        }))
    }
}

fn unreadable() -> Failure {
    Box::new(Refused::new(
        "EmailQueue.Unreadable",
        "What is kept of a queued email cannot be read.",
    ))
}

// A queued email that cannot be opened, with its key or as an email, is the email's own fault, and
// is tried again and given up like any other that cannot be sent.
//
// A key store opened with another site's key is not: it is the queue's, and fails the sending,
// leaving every email as it was, so that a key set wrong does not give the whole queue up while it
// is put right.
fn is_unreadable(failure: &Failure) -> bool {
    failure.downcast_ref::<Refused>().is_some_and(|refusal| {
        matches!(
            refusal.code(),
            "AccountKeys.Tampered" | "EmailQueue.Unreadable"
        )
    })
}

fn cannot_be_opened(failure: &Failure) -> bool {
    failure.downcast_ref::<Refused>().is_some_and(|refusal| {
        refusal.code().starts_with("AccountKeys.") || refusal.code() == "EmailQueue.Unreadable"
    })
}

#[async_trait]
impl EmailQueue for PostgresEmailQueue {
    /// Puts `email` in the queue, in the transaction of the request being served.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over; and a key
    /// is the 32 bytes AES-256 takes.
    async fn queue(&self, email: EmailToQueue) -> Result<(), Failure> {
        let mut said = json!({ "to": email.to, "website": email.website, "fill": email.fill });
        if let Some(reply_to) = &email.reply_to {
            said["replyTo"] = Value::String(reply_to.clone());
        }
        let said = said.to_string();
        let sealed = match &email.account {
            Some(account) => match self.keys.encrypt_if_in_use(account.value(), &said).await? {
                Some(sealed) => sealed,
                // Forgotten, or never given a key: nothing is sent to it.
                None => return Ok(()),
            },
            None => self.keys.encrypt_for_site(&said)?,
        };
        sqlx::query(
            "insert into email_queue (id, account_id, kind, language, sealed, link_works_until, due_at)
             values ($1, $2, $3, $4, $5, to_timestamp($6 / 1000.0), to_timestamp($7 / 1000.0))",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(email.account.as_ref().map(|account| account.value().to_owned()))
        .bind(&email.kind)
        .bind(&email.language)
        .bind(sealed)
        .bind(email.link_works_until.map(ReadOnlyDate::to_millis))
        .bind(email.queued_at.to_millis())
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }
}
