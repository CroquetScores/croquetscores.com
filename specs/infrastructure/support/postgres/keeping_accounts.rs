//! The world and the steps of what keeps accounts: their keys and what is sealed with them, the
//! email queue, and the accounts found by their email address and by their Google account. The
//! features register, confirm, move and forget accounts in the same words, and the queue's are
//! written to accounts the keys seal, so each step is defined once, here. What stands behind them
//! is the Postgres event store, sealing account events with each account's key, on the scenario's
//! database (`infrastructure/support/postgres/kept_accounts.rs`). Included by the steps of those
//! features.
#[path = "../../../domain/support/lookup.rs"]
#[allow(dead_code)]
mod lookup;

// The application's own, so that what a world holds is shown one way across the layers. Only
// `Opaque` of it is used here.
#[path = "../../../application/support/competitions/opaque.rs"]
#[allow(dead_code)]
mod opaque;
pub use lookup::Lookup;

// The steps of each part of what keeps accounts, kept apart so that each can be read alone.
#[path = "keeping_accounts/event_kinds.rs"]
mod event_kinds;
#[path = "keeping_accounts/finding.rs"]
mod finding;
#[path = "keeping_accounts/keys.rs"]
mod keys;
#[path = "keeping_accounts/later.rs"]
mod later;
#[path = "keeping_accounts/queue.rs"]
mod queue;
#[path = "keeping_accounts/reading.rs"]
mod reading;
#[path = "keeping_accounts/registering.rs"]
mod registering;

use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::api_keys::api_key_operations::ApiKeyFound;
use croquetscores_application::ports::email::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::ports::email::email_sender::OutgoingEmail;
use croquetscores_application::ports::email::email_writer::EmailToWrite;
use croquetscores_domain::accounts::account::{Account, AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::email_queue::QueuedEmail;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use cucumber::{World, given};
use serde_json::Value;

use crate::kept_accounts::{Keeping, KeptAccounts, RecordingSender, RecordingWriter};

/// The moment a scenario that names none is at.
const THE_MOMENT: &str = "2026-09-19T10:00:00.000Z";

/// The features write a moment without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment.
pub fn moment(written: &str) -> ReadOnlyDate {
    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "the ending of a moment, not of a file name"
    )]
    let written = if written.ends_with(".000Z") {
        written.to_owned()
    } else {
        written.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_str(&written).expect("a moment")
}

/// The code of `failure` where it is a refusal, or its words where it is not.
pub fn code_of(failure: &Failure) -> String {
    failure
        .downcast_ref::<Refused>()
        .map_or_else(|| format!("{failure}"), |refused| refused.code().to_owned())
}

pub use opaque::Opaque;

pub use crate::kept_accounts::a_key;

/// What the next key is made with, and the keys made, by what the scenario calls them.
#[derive(Debug, Default)]
pub struct KeysMade {
    pub scope: Option<ApiKeyScope>,
    pub tournament: Option<String>,
    pub per_minute: Option<f64>,
    pub per_day: Option<f64>,
    pub new_per_minute: Option<f64>,
    pub new_per_day: Option<f64>,
    pub ids: HashMap<String, ApiKeyId>,
    pub found: Lookup<ApiKeyFound>,
    pub noted: Vec<String>,
}

#[derive(Debug, Default, World)]
pub struct KeepingAccounts {
    // What keeps the accounts, made the first time anything asks, writing and sending its emails
    // with the writer and the sender here, which the scenarios about the queue tell what to do.
    pub postgres: Option<Opaque<KeptAccounts>>,
    pub writer: Arc<RecordingWriter>,
    pub sender: Arc<RecordingSender>,
    /// What the scenario said the moment is, if it said.
    pub now: Option<ReadOnlyDate>,
    /// Every account kept, in the order it was first kept.
    pub kept: Vec<AccountId>,
    /// The accounts registered at each address, by the address as it is compared, each in the
    /// order they were kept.
    pub registered_at: HashMap<String, Vec<AccountId>>,
    /// The address, as it is compared, the first account registered at an address was registered
    /// at.
    pub first_registered_at: Option<String>,
    /// The account the scenario is doing things to.
    pub account: Option<Account>,
    // What reading accounts back found, in the order they were read, or how it was refused.
    pub read: Vec<Account>,
    /// The code of the last refusal, or the words of the last failure.
    pub failure: Option<String>,
    pub found: Lookup<AccountId>,
    /// The keys made of the accounts by API key read model, in `support/read_models/by_api_key.rs`.
    pub keys_made: KeysMade,
    /// The accounts found holding a role, where they were looked for.
    pub held_by_role: Option<Vec<AccountId>>,
    // The name found of an account, where it was looked for, and the rows of the table of names
    // noted, in support/read_models/names.rs.
    pub name_found: Lookup<String>,
    pub names_found: usize,
    pub names_noted: Vec<String>,
    // What was found of an account among those confirmed, and the rows of their table noted, in
    // support/read_models/confirmed.rs.
    pub confirmed_found: Lookup<
        croquetscores_application::operations::accounts::signing_in::signed_in_account::AccountSignedInTo,
    >,
    pub confirmed_noted: Vec<String>,
    pub noted: Vec<(i32, String, Value)>,
    pub encryptions: Vec<String>,
    // The check of the kinds of account event.
    pub known: Vec<String>,
    pub rewritten: Vec<String>,
    pub holding_nothing: Vec<String>,
    pub a_kind: Option<String>,
    pub not_accounted_for: Option<Vec<String>>,
    // The queue's scenarios.
    pub listed: Vec<QueuedEmail>,
    pub queued_in_order: Vec<String>,
    pub command: Option<(String, String, bool)>,
    /// How each of two appends sent at once was answered.
    pub outcomes: Vec<Option<String>>,
    /// The account an address was reserved for, before anything was kept of it.
    pub reserved: Option<AccountId>,
    /// The account a scenario is recording things on, before they are kept together.
    pub holding: Option<Account>,
    /// A key made for an account nothing was kept of, as it was kept then.
    pub key_made_before: Option<(AccountId, Vec<u8>)>,
    /// The read model of `read_models/accounts_by_google_account.feature`, with the key it names.
    pub keyed_google: Option<Opaque<Arc<AccountsByGoogleAccount>>>,
}

impl KeepingAccounts {
    /// The moment the scenario said it is, or the one a scenario that names none is at.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment a scenario that names none is at is written as a moment.
    pub fn moment(&self) -> ReadOnlyDate {
        self.now.unwrap_or_else(|| moment(THE_MOMENT))
    }

    /// What keeps the accounts.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet: `ensure` has not been called.
    pub fn postgres(&self) -> &KeptAccounts {
        &self.postgres.as_ref().expect("Nothing keeps accounts.").0
    }

    /// The scenario's database, which the accounts are kept in.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub fn database(&self) -> &crate::database::ScenarioDatabase {
        &self.postgres().database
    }

    /// The unit of work the accounts are kept through.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(&self.postgres().unit_of_work)
    }

    /// The stores and the queue the accounts are kept with.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub fn keeping(&self) -> &Keeping {
        &self.postgres().keeping
    }

    /// The read model of accounts by email address.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub fn by_address(&self) -> Arc<AccountsByEmailAddress> {
        Arc::clone(&self.postgres().by_address)
    }

    /// The hash the read model keeps of `address`.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says, or where `address` is not an email
    /// address.
    pub fn hash(&self, address: &str) -> String {
        self.postgres()
            .hash(&EmailAddress::new(address).expect("an email address"))
    }

    /// Everything that keeps accounts, on a database of the scenario's own, made the first time
    /// anything asks.
    ///
    /// # Panics
    ///
    /// As `KeptAccounts::stand_up` does: where the scenario's database cannot be made.
    pub async fn ensure(&mut self) {
        if self.postgres.is_none() {
            let postgres =
                KeptAccounts::stand_up(Arc::clone(&self.writer), Arc::clone(&self.sender)).await;
            self.postgres = Some(Opaque(postgres));
        }
    }

    /// Keeps accounts with `site_key` from now on: its key store, and the store and queue sealing
    /// with it.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or as `KeptAccounts::keep_with` does: where the key store
    /// refuses `site_key`.
    pub fn keep_with(&mut self, site_key: &str) {
        self.postgres
            .as_mut()
            .expect("Nothing keeps accounts.")
            .0
            .keep_with(site_key);
    }

    /// Keeps what `account` recorded, through the read model, as a command would, and notes it
    /// among the accounts kept. A refusal is kept for the scenario rather than failing the step.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where `registered_at` is not an email address.
    pub async fn keep(&mut self, mut account: Account, registered_at: Option<&str>) {
        let id = account.id().clone();
        let outcome = self
            .postgres()
            .append(&id, account.expected_version(), account.recorded())
            .await;
        match outcome {
            Ok(()) => {
                let _kept = account.hand_over();
                self.failure = None;
                if !self.kept.contains(&id) {
                    self.kept.push(id.clone());
                    if let Some(address) = registered_at {
                        let comparable = EmailAddress::new(address)
                            .expect("an email address")
                            .comparable();
                        self.first_registered_at
                            .get_or_insert_with(|| comparable.clone());
                        self.registered_at
                            .entry(comparable)
                            .or_default()
                            .push(id.clone());
                    }
                }
            }
            Err(failure) => self.failure = Some(code_of(&failure)),
        }
        self.account = Some(account);
    }

    /// Registers the account `id` at `address`, and keeps it.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or as `ensure` does: where the scenario's database
    /// cannot be made. Otherwise never in practice: only where `Account::register` does, and it
    /// says why it does not.
    pub async fn register(&mut self, address: &str, id: AccountId) {
        self.ensure().await;
        let at = self.moment();
        let account = Account::register(
            id,
            &EmailAddress::new(address).expect("an email address"),
            &self.hash(address),
            at,
        );
        self.keep(account, Some(address)).await;
    }

    /// The account the scenario is doing things to, read back afresh, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where no account has been registered, where nothing keeps accounts yet, or where the account
    /// cannot be read back.
    pub async fn the_account(&mut self) -> Account {
        let id = self
            .account
            .as_ref()
            .expect("No account has been registered.")
            .id()
            .clone();
        self.read_back(&id).await.expect("read back")
    }

    /// The account `id`, read back from its events as a command would load it.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        self.postgres().read_back(id).await
    }

    /// The account the scenario is doing things to, changed by `change`, and kept.
    ///
    /// # Panics
    ///
    /// As `the_account` does: where no account has been registered, where nothing keeps accounts
    /// yet, or where the account cannot be read back.
    pub async fn change(&mut self, change: impl FnOnce(&mut Account, ReadOnlyDate)) {
        let mut account = self.the_account().await;
        change(&mut account, self.moment());
        self.keep(account, None).await;
    }

    /// Every account registered at `address`, in the order they were kept.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address.
    pub fn registered_for(&self, address: &str) -> Vec<AccountId> {
        let comparable = EmailAddress::new(address)
            .expect("an email address")
            .comparable();
        self.registered_at
            .get(&comparable)
            .cloned()
            .unwrap_or_default()
    }

    /// The account kept at `position`, counted from one, in the order they were first kept.
    ///
    /// # Panics
    ///
    /// Where fewer than `position` accounts were kept, or where `position` is nought.
    pub fn kept_at(&self, position: usize) -> AccountId {
        self.kept
            .get(position - 1)
            .cloned()
            .unwrap_or_else(|| panic!("No account was kept {position}th."))
    }

    /// Makes the last account registered at `address` the one the scenario is doing things to.
    ///
    /// # Panics
    ///
    /// Where no account was registered at `address`, where `address` is not an email address, or
    /// where the account cannot be read back.
    pub async fn the_account_for(&mut self, address: &str) {
        let id = self
            .registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."));
        let account = self.read_back(&id).await.expect("read back");
        self.account = Some(account);
    }

    /// `work` in a request of its own, as a command's would be.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub async fn request<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: std::future::Future<Output = Result<T, Failure>>,
    {
        self.postgres().request(work).await
    }

    /// `work` in a request of its own with its writes kept back and sent together, as a rebuild of
    /// the read models does its work.
    ///
    /// # Errors
    ///
    /// As `KeptAccounts::rebuilding` fails.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where `work` panics.
    pub async fn rebuilding<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: std::future::Future<Output = Result<T, Failure>>,
    {
        self.postgres().rebuilding(work).await
    }

    /// The rows `sql` answers.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the database cannot be reached or does not answer
    /// `sql`.
    pub async fn rows(&self, sql: &'static str) -> Vec<String> {
        self.postgres().rows(sql).await
    }

    /// The rows `sql` answers, given `bound` as its one parameter.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the database cannot be reached or does not answer
    /// `sql`.
    pub async fn rows_bound(&self, sql: &'static str, bound: &str) -> Vec<String> {
        sqlx::query_scalar(sql)
            .bind(bound)
            .fetch_all(&mut self.database().connect().await)
            .await
            .expect("the rows")
    }

    /// The events kept of the account `id`, in order: the version, the name and the data of each.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the database cannot be reached or read.
    pub async fn events_of(&self, id: &AccountId) -> Vec<(i32, String, Value)> {
        self.postgres().events_of(id).await
    }

    /// Queues `email` in a request of its own, and keeps the code of a refusal.
    ///
    /// # Panics
    ///
    /// As `ensure` does: where the scenario's database cannot be made.
    pub async fn queue_email(&mut self, email: EmailToQueue) {
        self.ensure().await;
        let queue = Arc::clone(&self.keeping().queue);
        if let Err(failure) = self
            .request(|| async { queue.queue(email.clone()).await })
            .await
        {
            self.failure = Some(code_of(&failure));
        }
    }

    /// An email of `kind` to `to`, queued now, in English, for the site.
    ///
    /// # Panics
    ///
    /// Never in practice, as `moment` says.
    pub fn email(&self, kind: &str, to: &str) -> EmailToQueue {
        EmailToQueue {
            kind: kind.to_owned(),
            to: to.to_owned(),
            account: None,
            reply_to: None,
            language: "en".to_owned(),
            website: "croquetscores.com".to_owned(),
            fill: BTreeMap::new(),
            link_works_until: None,
            queued_at: self.moment(),
        }
    }

    /// Every email in the queue.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the queue cannot be read.
    pub async fn emails(&self) -> Vec<QueuedEmail> {
        self.postgres().emails().await
    }

    /// Sends every email due at `at`, and keeps the code of a failure.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `postgres` says.
    pub async fn send_at(&mut self, at: ReadOnlyDate) {
        if let Err(failure) = self.postgres().send_at(at).await {
            self.failure = Some(code_of(&failure));
        }
    }

    /// The one email in the queue.
    ///
    /// # Panics
    ///
    /// Where the queue does not hold exactly one email, where nothing keeps accounts yet, or where
    /// the queue cannot be read.
    pub async fn the_email(&self) -> QueuedEmail {
        let emails = self.emails().await;
        assert_eq!(emails.len(), 1, "The queue holds {} emails.", emails.len());
        emails.into_iter().next().expect("one email")
    }

    /// Every email the sender was given, in the order it was given them.
    ///
    /// # Panics
    ///
    /// Where a lock on what was sent has been poisoned by a panic while it was held.
    pub fn sent(&self) -> Vec<OutgoingEmail> {
        self.sender.sent.lock().expect("what was sent").clone()
    }

    /// Every email the writer was asked to write, in the order it was asked.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked has been poisoned by a panic while it was held.
    pub fn asked(&self) -> Vec<EmailToWrite> {
        self.writer.asked.lock().expect("what was asked").clone()
    }
}

// Starting -----------------------------------------------------------------

/// Stands up everything that keeps accounts, on a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says.
#[given(expr = "the site's key")]
#[given(expr = "an account key store")]
#[given(expr = "an email queue")]
#[given(expr = "the accounts by email address read model, with its key")]
async fn keeping_accounts(world: &mut KeepingAccounts) {
    world.ensure().await;
}

/// Says the moment it is.
///
/// # Panics
///
/// Where `written` is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut KeepingAccounts, written: String) {
    world.now = Some(moment(&written));
}
