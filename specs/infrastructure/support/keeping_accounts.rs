//! The world and the steps of what keeps accounts: their keys and what is sealed with them, the
//! email queue, and the accounts found by their email address and by their Google account. The
//! features register, confirm, move and forget accounts in the same words, and the queue's are
//! written to accounts the keys seal, so each step is defined once, here. What stands behind them
//! is the Postgres event store, sealing account events with each account's key, on the scenario's
//! database (`infrastructure/support/kept_accounts.rs`). Included by the steps of those features.
#[path = "../../domain/support/lookup.rs"]
#[allow(dead_code)]
mod lookup;

// The application's own, so that what a world holds is shown one way across the layers. Only
// `Opaque` of it is used here.
#[path = "../../application/support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
pub use lookup::Lookup;
use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::api_key_operations::ApiKeyFound;
use croquetscores_application::ports::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::ports::email_sender::OutgoingEmail;
use croquetscores_application::ports::email_writer::EmailToWrite;
use croquetscores_application::ports::event_store::EventStore;
use croquetscores_application::ports::projection::Projection;
use croquetscores_domain::accounts::account::{Account, AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::{Event, Kind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::account_event_sealing::PERSONAL;
use croquetscores_infrastructure::account_keys::AccountKeys;
use croquetscores_infrastructure::postgres::email_queue::QueuedEmail;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::Row;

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
    /// The keys made of the accounts by API key read model, in `support/by_api_key.rs`.
    pub keys_made: KeysMade,
    /// The accounts found holding a role, where they were looked for.
    pub held_by_role: Option<Vec<AccountId>>,
    // The name found of an account, where it was looked for, and the rows of the table of names
    // noted, in support/names.rs.
    pub name_found: Lookup<String>,
    pub names_found: usize,
    pub names_noted: Vec<String>,
    // What was found of an account among those confirmed, and the rows of their table noted, in
    // support/confirmed.rs.
    pub confirmed_found: Lookup<
        croquetscores_application::operations::accounts::signed_in_account::AccountSignedInTo,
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

// Registering, and what is done to an account ------------------------------

/// Registers an account at `address`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made, as
/// `KeepingAccounts::register` says.
#[given(expr = "an account is registered at {string}")]
#[when(expr = "an account is registered at {string}")]
#[given(expr = "another account is registered at {string}")]
#[when(expr = "another account is registered at {string}")]
#[given(expr = "an account for {string} is registered")]
#[when(expr = "an account for {string} is registered")]
#[given(expr = "another account for {string} is registered")]
#[when(expr = "another account for {string} is registered")]
async fn an_account_is_registered(world: &mut KeepingAccounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

/// Registers the account `id` at `address`, and keeps it.
///
/// # Panics
///
/// Where `id` is not an account's id, `address` is not an email address, or the scenario's database
/// cannot be made. Where `KeepingAccounts::register` does, as it says.
#[given(expr = "an account {string} is registered at {string}")]
#[when(expr = "an account {string} is registered at {string}")]
async fn an_account_with_its_id_is_registered(
    world: &mut KeepingAccounts,
    id: String,
    address: String,
) {
    world
        .register(&address, AccountId::from_str(&id).expect("an account's id"))
        .await;
}

/// Registers an account at `address`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made, as
/// `KeepingAccounts::register` says.
#[given(expr = "an account for {string}")]
async fn an_account_for(world: &mut KeepingAccounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

/// Brings an account at `address` over in the import, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made. Otherwise
/// never in practice: only where `Account::bring_over` does, and it says why it does not.
#[given(expr = "an account for {string} is brought over by the import")]
async fn brought_over(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::new("Sam Someone").expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        "the imported hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

/// Appends a registration to a new account's stream, expecting the stream to be at version 1
/// already, and keeps the code of its refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made. Otherwise never in practice: only where
/// `Account::register` does, and it says why it does not.
#[when(expr = "an account is registered expecting its stream to have been added to")]
async fn registered_expecting_more(world: &mut KeepingAccounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::new("someone@example.com").expect("an email address");
    let account = Account::register(
        id.clone(),
        &address,
        &world.hash("someone@example.com"),
        world.moment(),
    );
    let events = account.recorded().to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let outcome = world
        .request(|| async { projecting.append_events(id.value(), 1, &events).await })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Confirms the account's email address, giving it the name `name`, and keeps it.
///
/// # Panics
///
/// Where `name` is not a person's name, no account has been registered, it cannot be read back, or
/// the account refuses to be confirmed. Otherwise never in practice: only where `Account::confirm`
/// does, and it says why it does not.
#[given(expr = "the account's email address is confirmed as {string}")]
#[when(expr = "the account's email address is confirmed as {string}")]
async fn confirmed_as(world: &mut KeepingAccounts, name: String) {
    let name = PersonName::new(&name).expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

/// Confirms the address of the account last registered at `address`, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, `address` is not an email address, the account
/// cannot be read back, or it refuses to be confirmed. Otherwise never in practice: only where
/// `Account::confirm` does, and it says why it does not.
#[given(expr = "the account for {string} confirms its address")]
#[when(expr = "the account for {string} confirms its address")]
async fn the_account_for_confirms(world: &mut KeepingAccounts, address: String) {
    world.the_account_for(&address).await;
    let name = PersonName::new("Sam Someone").expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

/// Changes the account's name to `name`, and keeps it.
///
/// # Panics
///
/// Where `name` is not a person's name, no account has been registered, it cannot be read back, or
/// the account refuses the name. Otherwise never in practice: only where `Account::change_name`
/// does, and it says why it does not.
#[given(expr = "the account's name is changed to {string}")]
#[when(expr = "the account's name is changed to {string}")]
async fn name_changed(world: &mut KeepingAccounts, name: String) {
    let name = PersonName::new(&name).expect("a name");
    world
        .change(|account, at| account.change_name(&name, at).expect("renamed"))
        .await;
}

/// Asks to move the account to `address`, as `reference`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, no account has been registered, it cannot be read back,
/// or the account refuses to be asked. Otherwise never in practice: only where
/// `Account::ask_to_change_email_address` does, and it says why it does not.
#[given(expr = "moving the account to {string} is asked for, as {string}")]
#[when(expr = "moving the account to {string} is asked for, as {string}")]
async fn moving_asked(world: &mut KeepingAccounts, address: String, reference: String) {
    let address = EmailAddress::new(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .ask_to_change_email_address(&address, &reference, at)
                .expect("asked");
        })
        .await;
}

/// Moves the account to `address`, keeping `hash` as its email address hash.
///
/// # Panics
///
/// Where `address` is not an email address, no account has been registered, it cannot be read back,
/// or the account refuses to be moved. Otherwise never in practice: only where
/// `Account::change_email_address` does, and it says why it does not.
#[given(expr = "the account is moved to {string} with the email address hash {string}")]
#[when(expr = "the account is moved to {string} with the email address hash {string}")]
async fn moved_with_hash(world: &mut KeepingAccounts, address: String, hash: String) {
    let address = EmailAddress::new(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// Moves the account last registered at `from` to `to`, confirming it first where it is not.
///
/// # Panics
///
/// Where no account was registered at `from`, either is not an email address, the account cannot be
/// read back, or it refuses to be confirmed or moved. Otherwise never in practice: only where
/// `Account::change_email_address` or `Account::confirm` does, and each says why it does not.
#[given(expr = "the account for {string} is moved to {string}")]
#[when(expr = "the account for {string} is moved to {string}")]
async fn the_account_for_is_moved(world: &mut KeepingAccounts, from: String, to: String) {
    world.the_account_for(&from).await;
    let hash = world.hash(&to);
    let address = EmailAddress::new(&to).expect("an email address");
    let name = PersonName::new("Sam Someone").expect("a name");
    // Only a confirmed account is moved, so one that is not is confirmed first.
    world
        .change(|account, at| {
            if !account.confirmed() {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed");
            }
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// Links the Google account `subject` to the account, and keeps it.
///
/// # Panics
///
/// Where no account has been registered, it cannot be read back, or the account refuses the Google
/// account. Otherwise never in practice: only where `Account::link_google_account` does, and it
/// says why it does not.
#[given(expr = "the Google account {string} is linked to the account")]
#[when(expr = "the Google account {string} is linked to the account")]
async fn google_linked(world: &mut KeepingAccounts, subject: String) {
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

/// Makes an API key labelled `label` for the account, and keeps it.
///
/// # Panics
///
/// Where `label` is not a key's label, no account has been registered, it cannot be read back, or
/// the account refuses to make the key. Otherwise never in practice: only where
/// `Account::create_api_key` does, and it says why it does not.
#[given(expr = "the account makes a key labelled {string}")]
async fn makes_a_key(world: &mut KeepingAccounts, label: String) {
    let label = ApiKeyLabel::new(&label).expect("a label");
    world
        .change(|account, at| {
            account
                .create_api_key(
                    &ApiKeyId::mint(),
                    "a hash of the key",
                    &label,
                    ApiKeyScope::Read,
                    None,
                    &ApiKeyLimits::usual(),
                    at,
                )
                .expect("made");
        })
        .await;
}

/// Forgets the account, and keeps it.
///
/// # Panics
///
/// Where no account has been registered, or it cannot be read back. Otherwise never in practice:
/// only where `Account::forget` does, and it says why it does not.
#[given(expr = "the account is forgotten")]
#[when(expr = "the account is forgotten")]
async fn the_account_is_forgotten(world: &mut KeepingAccounts) {
    world.change(Account::forget).await;
}

/// Forgets the first account kept, and keeps it.
///
/// # Panics
///
/// Where no account was kept, or it cannot be read back. Otherwise never in practice: only where
/// `Account::forget` does, and it says why it does not.
#[when(expr = "the first account is forgotten")]
async fn the_first_account_is_forgotten(world: &mut KeepingAccounts) {
    let first = world.kept_at(1);
    let account = world.read_back(&first).await.expect("read back");
    world.account = Some(account);
    world.change(Account::forget).await;
}

/// Forgets the account last registered at `address`, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, `address` is not an email address, or the account
/// cannot be read back. Otherwise never in practice: only where `Account::forget` does, and it says
/// why it does not.
#[given(expr = "the account for {string} is forgotten")]
#[when(expr = "the account for {string} is forgotten")]
async fn the_account_for_is_forgotten(world: &mut KeepingAccounts, address: String) {
    world.the_account_for(&address).await;
    world.change(Account::forget).await;
}

// Reading accounts back ------------------------------------------------------

/// Reads the account `id` back, and keeps it or the code of its refusal.
///
/// # Panics
///
/// As `KeepingAccounts::read_back` does: where nothing keeps accounts yet.
async fn reading(world: &mut KeepingAccounts, id: &AccountId) {
    match world.read_back(id).await {
        Ok(account) => world.read.push(account),
        Err(failure) => world.failure = Some(code_of(&failure)),
    }
}

/// Reads the account back, keeping it or the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, or nothing keeps accounts yet.
#[when(expr = "the account is read back")]
#[when(expr = "the account is read back with the new site's key")]
async fn the_account_is_read_back(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
}

/// Reads the account back twice, keeping each or the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, or nothing keeps accounts yet.
#[when(expr = "the account is read back twice")]
async fn read_back_twice(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
    reading(world, &id).await;
}

/// Reads the second account kept back, keeping it or the code of its refusal.
///
/// # Panics
///
/// Where fewer than two accounts were kept, or nothing keeps accounts yet.
#[when(expr = "the second account is read back")]
async fn the_second_account_is_read_back(world: &mut KeepingAccounts) {
    let second = world.kept_at(2);
    reading(world, &second).await;
}

impl KeepingAccounts {
    /// The account read back last.
    ///
    /// # Panics
    ///
    /// Where nothing was read back.
    pub fn last_read(&self) -> &Account {
        self.read
            .last()
            .unwrap_or_else(|| panic!("Nothing was read back: {:?}", self.failure))
    }
}

/// Checks the account read back last is called `name`.
///
/// # Panics
///
/// Where nothing was read back, or the account is called something else or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is called {string}")]
fn the_account_is_called(world: &mut KeepingAccounts, name: String) {
    assert_eq!(
        world.last_read().name().map(PersonName::as_str),
        Some(name.as_str())
    );
}

/// Checks the account read back last is reached at `address`.
///
/// # Panics
///
/// Where nothing was read back, or the account is reached at another address. Otherwise never in
/// practice: only where `Account::email_address` does, and it says why it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is reached at {string}")]
fn the_account_is_reached_at(world: &mut KeepingAccounts, address: String) {
    assert_eq!(world.last_read().email_address().as_str(), address);
}

/// Checks the account read back last is linked to the Google account `subject`.
///
/// # Panics
///
/// Where nothing was read back, or the account is linked to another Google account or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account is linked to the Google account {string}")]
#[then(expr = "the Google account kept for the account is {string}")]
fn the_google_account(world: &mut KeepingAccounts, subject: String) {
    assert_eq!(world.last_read().google_subject(), Some(subject.as_str()));
}

/// Checks the account was read back twice, called the same both times.
///
/// # Panics
///
/// Where it was not read back twice, or the two are called differently.
#[then(expr = "it is called the same both times")]
fn called_the_same(world: &mut KeepingAccounts) {
    assert_eq!(world.read.len(), 2, "It was not read back twice.");
    assert_eq!(world.read[0].name(), world.read[1].name());
}

/// Checks the account was reached at the same address both times it was read back.
///
/// # Panics
///
/// Where it was read back fewer than twice, or the two are reached at different addresses.
/// Otherwise never in practice: only where `Account::email_address` does, and it says why it does
/// not.
#[then(expr = "it is reached at the same address both times")]
fn reached_the_same(world: &mut KeepingAccounts) {
    assert_eq!(world.read[0].email_address(), world.read[1].email_address());
}

/// Checks the last refusal was `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "reading it is refused with {string}")]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut KeepingAccounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "It was not refused with it."
    );
}

/// Checks nothing was refused.
///
/// # Panics
///
/// Where it was refused.
#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut KeepingAccounts) {
    assert_eq!(world.failure, None, "It was refused.");
}

// The keys -----------------------------------------------------------------------

impl KeepingAccounts {
    /// The account key kept of `id`, sealed as it is kept, or nothing where none is.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the database cannot be reached or read.
    pub async fn kept_key_of(&self, id: &AccountId) -> Option<Vec<u8>> {
        let database = self.database();
        sqlx::query_scalar("select key from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_optional(&mut database.connect().await)
            .await
            .expect("the account keys")
    }

    /// The account's own key, opened with the site's key as the store opens it: the nonce, the tag,
    /// then the key, bound to the account.
    ///
    /// # Panics
    ///
    /// Where the account has no key, where what is kept is shorter than a nonce and a tag or cannot
    /// be opened with the site's key, where nothing keeps accounts yet, or where the database
    /// cannot be reached or read.
    pub async fn key_of(&self, id: &AccountId) -> Vec<u8> {
        let sealed = self.kept_key_of(id).await.expect("The account has no key.");
        let site_key: [u8; 32] = Sha256::digest(self.keeping().site_key.as_bytes()).into();
        let (nonce, rest) = sealed.split_at(12);
        let (tag, text) = rest.split_at(16);
        let nonce: [u8; 12] = nonce.try_into().expect("a nonce");
        Aes256Gcm::new_from_slice(&site_key)
            .expect("a key")
            .decrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: &[text, tag].concat(),
                    aad: id.value().as_bytes(),
                },
            )
            .expect("the account's key, opened")
    }
}

/// Checks a key is kept for the account.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or no key is kept for it.
#[then(expr = "the account has a key")]
async fn the_account_has_a_key(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert!(world.kept_key_of(&id).await.is_some(), "It has no key.");
}

/// Checks the keys of the first two accounts kept differ.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no key or one that cannot be opened, as
/// `KeepingAccounts::key_of` says, or the two are the same.
#[then(expr = "the two accounts' keys differ")]
async fn the_two_keys_differ(world: &mut KeepingAccounts) {
    let (first, second) = (world.kept_at(1), world.kept_at(2));
    assert_ne!(world.key_of(&first).await, world.key_of(&second).await);
}

/// Checks no row of the key store holds the account's own key as it is.
///
/// # Panics
///
/// Where no account has been registered, its key cannot be opened, as `KeepingAccounts::key_of`
/// says, the database cannot be read, or a row holds the key.
#[then(expr = "no row of the account key store contains the account's key")]
async fn no_row_holds_the_key(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let key = world.key_of(&id).await;
    let database = world.database();
    let rows: Vec<Vec<u8>> = sqlx::query_scalar("select key from account_keys")
        .fetch_all(&mut database.connect().await)
        .await
        .expect("the keys");
    for row in rows {
        assert!(
            !row.windows(key.len())
                .any(|window| window == key.as_slice()),
            "A row holds the key."
        );
    }
}

/// Checks the key store holds no key.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or it holds a key.
#[then(expr = "no key was made")]
async fn no_key_was_made(world: &mut KeepingAccounts) {
    assert_eq!(
        world
            .rows("select account_id from account_keys")
            .await
            .len(),
        0
    );
}

/// Checks no event kept of the account holds `words`.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event holds them.
#[then(expr = "nothing kept of the account's events contains {string}")]
async fn nothing_kept_contains(world: &mut KeepingAccounts, words: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    for (_, _, data) in world.events_of(&id).await {
        assert!(
            !data.to_string().contains(&words),
            "An event holds it: {data}"
        );
    }
}

/// What the named event of the account at `position` keeps as its name.
///
/// # Panics
///
/// Where fewer than `position` accounts were kept, where the account has no confirming, or where
/// the database cannot be reached or read.
async fn kept_name_of(world: &KeepingAccounts, position: usize) -> Value {
    let id = world.kept_at(position);
    world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, name, _)| name == "account-email-address-confirmed")
        .map(|(_, _, data)| data["name"].clone())
        .expect("a confirming")
}

/// Checks what the confirmings of the first two accounts keep as their names differs.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no confirming, the database cannot be read,
/// or the two are the same.
#[then(expr = "what is kept of the two names differs")]
async fn the_two_names_differ(world: &mut KeepingAccounts) {
    assert_ne!(kept_name_of(world, 1).await, kept_name_of(world, 2).await);
}

/// Encrypts `text` for the account twice, keeping both.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the key store refuses to
/// encrypt.
#[when(expr = "{string} is encrypted for the account twice")]
async fn encrypted_twice(world: &mut KeepingAccounts, text: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let keys = Arc::clone(&world.keeping().keys);
    for _ in 0..2 {
        let encrypted = world
            .request(|| async { keys.encrypt(id.value(), &text).await })
            .await
            .expect("encrypted");
        world.encryptions.push(encrypted);
    }
}

/// Checks the two encryptions made differ.
///
/// # Panics
///
/// Where fewer than two encryptions were made, or the two are the same.
#[then(expr = "the two encryptions differ")]
fn the_two_encryptions_differ(world: &mut KeepingAccounts) {
    assert_ne!(world.encryptions[0], world.encryptions[1]);
}

/// Altering what is kept of the confirming's name of the account at `position`, by writing `name`
/// over it, where the store cannot see.
///
/// # Panics
///
/// Where fewer than `position` accounts were kept, where the account has no confirming, or where
/// the database cannot be reached or does not take the change.
async fn write_name_over(world: &KeepingAccounts, position: usize, name: Value) {
    let id = world.kept_at(position);
    let (version, _, mut data) = world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, kind, _)| kind == "account-email-address-confirmed")
        .expect("a confirming");
    data["name"] = name;
    let database = world.database();
    sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
        .bind(id.value())
        .bind(version)
        .bind(data)
        .execute(&mut database.connect().await)
        .await
        .expect("altered");
}

/// Alters one letter of what the first account's confirming keeps as its name, where the store
/// cannot see.
///
/// # Panics
///
/// Where no account was kept, it has no confirming, what it keeps as the name is not text of at
/// least five bytes, the letter changed is not one byte, or the database cannot be reached or does
/// not take the change.
#[given(expr = "what is kept of the account's name has been altered in the database")]
async fn the_name_is_altered(world: &mut KeepingAccounts) {
    let kept = kept_name_of(world, 1).await;
    let text = kept.as_str().expect("a name kept as text").to_owned();
    let at = text.len() - 5;
    let changed = if &text[at..=at] == "A" { "B" } else { "A" };
    let altered = format!("{}{changed}{}", &text[..at], &text[at + 1..]);
    write_name_over(world, 1, Value::String(altered)).await;
}

/// Copies what the first account's confirming keeps as its name over the second's, where the
/// store cannot see.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no confirming, or the database cannot be
/// reached or does not take the change.
#[given(
    expr = "what is kept of the first account's name has been copied over the second account's in the database"
)]
async fn the_name_is_copied(world: &mut KeepingAccounts) {
    let first = kept_name_of(world, 1).await;
    write_name_over(world, 2, first).await;
}

/// Notes every event kept of the account, as it is kept.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// read.
#[given(expr = "every event is noted")]
async fn every_event_is_noted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    world.noted = world.events_of(&id).await;
}

/// Checks every event noted of the account is still kept.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event noted is gone.
#[then(expr = "the account's events are all still kept")]
async fn all_still_kept(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let now: Vec<i32> = world
        .events_of(&id)
        .await
        .into_iter()
        .map(|(version, _, _)| version)
        .collect();
    for (version, _, _) in &world.noted {
        assert!(now.contains(version), "Event {version} is gone.");
    }
}

/// Checks every event noted that held something personal is kept differently now.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or such an event is gone or is kept as it was.
#[then(expr = "every event that held something personal is kept differently")]
async fn personal_kept_differently(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let now = world.events_of(&id).await;
    for (version, name, data) in &world.noted {
        if !PERSONAL.iter().any(|(kind, _)| kind == name) {
            continue;
        }
        let later = now
            .iter()
            .find(|(at, _, _)| at == version)
            .expect("still kept");
        assert_ne!(&later.2, data, "{name} is kept as it was.");
    }
}

/// Makes an account key store with no site's key, keeping the code of its refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says.
#[when(expr = "an account key store is made with no site's key")]
async fn made_with_no_site_key(world: &mut KeepingAccounts) {
    world.ensure().await;
    world.failure = AccountKeys::new(world.unit_of_work(), None)
        .err()
        .map(|refused| refused.code().to_owned());
}

/// Keeps accounts with a new site's key from now on.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the key store refuses the key, as
/// `KeepingAccounts::keep_with` says.
#[given(expr = "the account key store is made again with a different site's key")]
fn made_again_with_another_key(world: &mut KeepingAccounts) {
    world.keep_with(&a_key());
}

/// Changes the site's key to a new one, noting every event kept beforehand.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, the key store refuses to change
/// the key, or it refuses the new one.
#[when(expr = "the site's key is changed to a new one")]
async fn the_site_key_is_changed(world: &mut KeepingAccounts) {
    // What every event was before, to say afterwards that none was rewritten.
    let ids = world.kept.clone();
    world.noted.clear();
    for id in &ids {
        let events = world.events_of(id).await;
        world.noted.extend(events);
    }
    let new_key = a_key();
    let keys = Arc::clone(&world.keeping().keys);
    world
        .request(|| async { keys.change_site_key(&new_key).await })
        .await
        .expect("changed");
    world.keep_with(&new_key);
}

/// Checks every event of the accounts kept is kept exactly as it was noted.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or an event is kept differently.
#[then(expr = "every event is kept exactly as it was before")]
async fn every_event_as_before(world: &mut KeepingAccounts) {
    let ids = world.kept.clone();
    let mut now = Vec::new();
    for id in &ids {
        now.extend(world.events_of(id).await);
    }
    assert_eq!(now, world.noted);
}

// The kinds of account event ---------------------------------------------------

/// The kinds of account event that hold nothing personal: no name, no email address and no Google
/// account. A kind is added here only after reading what it holds, and one that holds something
/// personal is added to what forgetting rewrites, `PERSONAL` in `account_event_sealing.rs`,
/// instead.
const HOLDING_NOTHING_PERSONAL: &[&str] = &[
    "account-signed-in",
    "account-password-hashed-again",
    "account-password-set",
    "account-forgotten",
    "account-role-added",
    "account-role-removed",
    "account-api-key-revoked",
    "account-api-key-limits-changed",
];

/// A kind made up for the scenarios, which is only ever what a scenario says of it.
const A_KIND: &str = "account-example-happened";

#[given(expr = "a kind of account event the site knows")]
fn a_kind_the_site_knows(world: &mut KeepingAccounts) {
    world.known = vec![A_KIND.to_owned()];
    world.a_kind = Some(A_KIND.to_owned());
}

#[given(expr = "every kind of account event the site knows")]
fn every_kind(world: &mut KeepingAccounts) {
    world.known = Kind::ALL
        .iter()
        .map(|kind| kind.name())
        .filter(|name| name.starts_with("account-"))
        .map(str::to_owned)
        .collect();
    world.rewritten = PERSONAL
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    world.holding_nothing = HOLDING_NOTHING_PERSONAL
        .iter()
        .map(|kind| (*kind).to_owned())
        .collect();
}

/// Checks forgetting does not rewrite the kind of account event.
///
/// # Panics
///
/// Where no kind has been named, or forgetting rewrites it.
#[given(expr = "forgetting does not rewrite it")]
fn forgetting_does_not_rewrite_it(world: &mut KeepingAccounts) {
    assert!(
        !world
            .rewritten
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

/// Makes forgetting rewrite the kind of account event.
///
/// # Panics
///
/// Where no kind has been named.
#[given(expr = "forgetting rewrites it")]
fn forgetting_rewrites_it(world: &mut KeepingAccounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.rewritten.push(kind);
}

/// Checks the kind of account event is not said to hold nothing personal.
///
/// # Panics
///
/// Where no kind has been named, or it is said to hold nothing personal.
#[given(expr = "it is not said to hold nothing personal")]
fn not_said_to_hold_nothing(world: &mut KeepingAccounts) {
    assert!(
        !world
            .holding_nothing
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

/// Says the kind of account event holds nothing personal.
///
/// # Panics
///
/// Where no kind has been named.
#[given(expr = "it is said to hold nothing personal")]
fn said_to_hold_nothing(world: &mut KeepingAccounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.holding_nothing.push(kind);
}

#[when(expr = "the kinds of account event are checked")]
fn the_kinds_are_checked(world: &mut KeepingAccounts) {
    world.not_accounted_for = Some(
        world
            .known
            .iter()
            .filter(|kind| !world.rewritten.contains(kind) && !world.holding_nothing.contains(kind))
            .cloned()
            .collect(),
    );
}

/// Checks the kind made up for the scenarios is the only one named as not accounted for.
///
/// # Panics
///
/// Where the kinds have not been checked, or another set of kinds is named.
#[then(expr = "the kind is named as not accounted for")]
fn the_kind_is_named(world: &mut KeepingAccounts) {
    assert_eq!(world.not_accounted_for, Some(vec![A_KIND.to_owned()]));
}

/// Checks every kind of account event is accounted for.
///
/// # Panics
///
/// Where the kinds have not been checked, or a kind is named as not accounted for.
#[then(expr = "nothing is named as not accounted for")]
fn nothing_is_named(world: &mut KeepingAccounts) {
    assert_eq!(
        world.not_accounted_for,
        Some(Vec::new()),
        "A kind of account event is neither rewritten by forgetting nor said to hold nothing personal. Add it to PERSONAL in account_event_sealing.rs if it holds a name, an email address or a Google account, and to HOLDING_NOTHING_PERSONAL here if not."
    );
}

// Finding accounts by their address ----------------------------------------------

/// Looks for the account for `address` in the read model, keeping what is found.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `address` is not an email address, or the read
/// model fails to look.
#[when(expr = "the account for {string} is looked for")]
async fn looked_for(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let by_address = world.by_address();
    let address = EmailAddress::new(&address).expect("an email address");
    world.found = world
        .request(|| async { by_address.find(&address).await })
        .await
        .expect("looked")
        .into();
}

/// Looks for the confirmed account for `address` in the read model, keeping what is found.
///
/// # Panics
///
/// Where nothing keeps accounts yet, `address` is not an email address, or the read model fails to
/// look.
#[when(expr = "the confirmed account for {string} is looked for")]
async fn confirmed_looked_for(world: &mut KeepingAccounts, address: String) {
    let by_address = world.by_address();
    let address = EmailAddress::new(&address).expect("an email address");
    world.found = world
        .request(|| async { by_address.find_confirmed(&address).await })
        .await
        .expect("looked")
        .into();
}

/// Checks something was looked for, and nothing was found.
///
/// # Panics
///
/// Where nothing was looked for, or something was found.
#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut KeepingAccounts) {
    assert_eq!(
        world.found,
        Lookup::NothingFound,
        "Something was found, or nothing was looked for."
    );
}

/// Checks the first account registered is what was found.
///
/// # Panics
///
/// Where something else, or nothing, was found.
#[then(expr = "it is found")]
fn it_is_found(world: &mut KeepingAccounts) {
    let first = world
        .first_registered_at
        .as_ref()
        .and_then(|address| world.registered_at.get(address))
        .and_then(|ids| ids.first())
        .cloned();
    assert_eq!(world.found.as_found().cloned(), first);
}

/// Checks the second account registered at the first address is what was found.
///
/// # Panics
///
/// Where something else, or nothing, was found.
#[then(expr = "the other account is found")]
fn the_other_is_found(world: &mut KeepingAccounts) {
    let other = world
        .first_registered_at
        .as_ref()
        .and_then(|address| world.registered_at.get(address))
        .and_then(|ids| ids.get(1))
        .cloned();
    assert_eq!(world.found.as_found().cloned(), other);
}

/// Checks the read model of accounts by email address holds `count` rows.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or it holds another number.
#[then(expr = "the read model holds {int} row(s)")]
async fn the_read_model_holds(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(
        world
            .rows("select account_id from accounts_by_email_address")
            .await
            .len(),
        count
    );
}

/// Checks no row of the read model of accounts by email address holds an address hash.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the read model holds no address hash")]
async fn holds_no_hash(world: &mut KeepingAccounts) {
    let held = world
        .rows(
            "select account_id from accounts_by_email_address where email_address_hash is not null",
        )
        .await;
    assert!(held.is_empty());
}

/// Every row of the read model of accounts by email address, as JSON.
///
/// # Panics
///
/// As `KeepingAccounts::rows` does: where nothing keeps accounts yet, or where the database cannot
/// be reached or read.
async fn rows_as_text(world: &KeepingAccounts) -> Vec<String> {
    world
        .rows("select row_to_json(accounts_by_email_address)::text from accounts_by_email_address")
        .await
}

/// Checks no row of the read model of accounts by email address holds `words`.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds them.
#[then(expr = "no row of the read model contains {string}")]
async fn no_row_contains(world: &mut KeepingAccounts, words: String) {
    for row in rows_as_text(world).await {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

/// Checks no row of the read model of accounts by email address holds the SHA-256 of `words`, in
/// hex.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds it.
#[then(expr = "no row of the read model contains the SHA-256 of {string}")]
async fn no_row_contains_the_sha256(world: &mut KeepingAccounts, words: String) {
    let plain = hex::encode(Sha256::digest(words.as_bytes()));
    for row in rows_as_text(world).await {
        assert!(!row.contains(&plain), "A row holds it: {row}");
    }
}

/// The first event of `kind` of the first account kept, projected again by itself.
///
/// # Panics
///
/// Where no account was kept, where the first has no event of `kind`, where nothing keeps accounts
/// yet, or where its events cannot be read or the read model does not take the event.
async fn projected_again(world: &mut KeepingAccounts, kind: &str) {
    let first = world.kept_at(1);
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.events(first.value()).await })
        .await
        .expect("read");
    let event = events
        .into_iter()
        .find(|event| event.name() == kind)
        .expect("the event");
    let by_address = world.by_address();
    world
        .request(|| async {
            by_address
                .project(first.value(), 1, std::slice::from_ref(&event))
                .await
        })
        .await
        .expect("projected");
}

/// Projects the first account's registering again, by itself.
///
/// # Panics
///
/// Where no account was kept, or as `projected_again` does: the event cannot be read or is not
/// taken.
#[when(expr = "its registering is projected again")]
async fn registering_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-registered").await;
}

/// Projects the first account's confirming again, by itself.
///
/// # Panics
///
/// Where no account was kept, it has no confirming, or as `projected_again` does: the event cannot
/// be read or is not taken.
#[when(expr = "its confirming is projected again")]
async fn confirming_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-email-address-confirmed").await;
}

/// Projects the first account's forgetting again, by itself.
///
/// # Panics
///
/// Where no account was kept, it has no forgetting, or as `projected_again` does: the event cannot
/// be read or is not taken.
#[when(expr = "its forgetting is projected again")]
async fn forgetting_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-forgotten").await;
}

/// Projects the first account's move to another address again, by itself.
///
/// # Panics
///
/// Where no account was kept, it was never moved, or as `projected_again` does: the event cannot be
/// read or is not taken.
#[when(expr = "its move is projected again")]
async fn move_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-email-address-changed").await;
}

/// Deletes every account's key, straight from the key store's table.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the database cannot be reached or does not take the
/// deletion.
#[given(expr = "every account's key is deleted")]
async fn every_key_is_deleted(world: &mut KeepingAccounts) {
    let database = world.database();
    sqlx::query("delete from account_keys")
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

/// Rebuilt as rebuilding the read models does: emptied, then each account's stream in turn, in the
/// order given.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::postgres` says.
async fn rebuild(world: &mut KeepingAccounts, streams: Vec<AccountId>) {
    let by_address = world.by_address();
    let store = Arc::clone(&world.keeping().store);
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            by_address.clear().await?;
            for (stream, events) in &read {
                by_address
                    .rebuild_from_stream(stream.value(), events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Rebuilds the read model from the accounts kept, in the order they were kept.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from the accounts kept, the newest first.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut KeepingAccounts) {
    let streams = world.kept.iter().rev().cloned().collect();
    rebuild(world, streams).await;
}

/// Checks the rebuild did not fail.
///
/// # Panics
///
/// Where it failed.
#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut KeepingAccounts) {
    assert_eq!(world.failure, None, "It failed.");
}

// The queue -------------------------------------------------------------------------

#[given(expr = "a command that queues the email {string} for {string}")]
fn a_command_that_queues(world: &mut KeepingAccounts, kind: String, to: String) {
    world.command = Some((kind, to, false));
}

/// Makes the command fail once it has queued its email.
///
/// # Panics
///
/// Where there is no command.
#[given(expr = "the command fails after queueing it")]
fn the_command_fails(world: &mut KeepingAccounts) {
    world.command.as_mut().expect("There is no command.").2 = true;
}

/// Sends the command in a request of its own, keeping the code of its failure.
///
/// # Panics
///
/// Where there is no command, or nothing keeps accounts yet.
#[when(expr = "the command is sent")]
async fn the_command_is_sent(world: &mut KeepingAccounts) {
    let (kind, to, fails) = world.command.clone().expect("There is no command.");
    let email = world.email(&kind, &to);
    let queue = Arc::clone(&world.keeping().queue);
    let outcome = world
        .request(|| async {
            queue.queue(email.clone()).await?;
            if fails {
                return Err("The command failed after queueing.".into());
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Queues an email of `kind` to `to`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} has been queued for {string}")]
#[when(expr = "the email {string} has been queued for {string}")]
#[given(expr = "the email {string} is queued for {string}")]
#[when(expr = "the email {string} is queued for {string}")]
async fn queued_for(world: &mut KeepingAccounts, kind: String, to: String) {
    let email = world.email(&kind, &to);
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` at `at`, keeping the code of a refusal.
///
/// # Panics
///
/// Where `at` is not a moment, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} at {string}")]
#[when(expr = "the email {string} is queued for {string} at {string}")]
async fn queued_for_at(world: &mut KeepingAccounts, kind: String, to: String, at: String) {
    let email = EmailToQueue {
        queued_at: moment(&at),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` at `at`, with a link that works until `until`, keeping the
/// code of a refusal.
///
/// # Panics
///
/// Where `at` or `until` is not a moment, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says.
#[given(
    expr = "the email {string} is queued for {string} at {string} with a link that works until {string}"
)]
async fn queued_with_a_link_until(
    world: &mut KeepingAccounts,
    kind: String,
    to: String,
    at: String,
    until: String,
) {
    let mut email = EmailToQueue {
        queued_at: moment(&at),
        link_works_until: Some(moment(&until)),
        ..world.email(&kind, &to)
    };
    email.fill.insert(
        "link".to_owned(),
        "https://croquetscores.com/a-link".to_owned(),
    );
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` in `language`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} in {string}")]
#[when(expr = "the email {string} is queued for {string} in {string}")]
async fn queued_in(world: &mut KeepingAccounts, kind: String, to: String, language: String) {
    let email = EmailToQueue {
        language,
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to`, with replies going to `reply_to`, keeping the code of a
/// refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} with replies to {string}")]
#[when(expr = "the email {string} is queued for {string} with replies to {string}")]
async fn queued_with_replies(
    world: &mut KeepingAccounts,
    kind: String,
    to: String,
    reply_to: String,
) {
    let email = EmailToQueue {
        reply_to: Some(reply_to),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` with the link `link`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} with the link {string}")]
#[when(expr = "the email {string} is queued for {string} with the link {string}")]
async fn queued_with_the_link(world: &mut KeepingAccounts, kind: String, to: String, link: String) {
    let mut email = world.email(&kind, &to);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

impl KeepingAccounts {
    /// An email of `kind` for the account the scenario is doing things to, at its address.
    ///
    /// # Panics
    ///
    /// Where no account has been registered. Otherwise never in practice: only where
    /// `Account::email_address` does, and it says why it does not.
    pub fn email_for_the_account(&self, kind: &str) -> EmailToQueue {
        let account = self.account.as_ref().expect("No account.");
        EmailToQueue {
            account: Some(account.id().clone()),
            ..self.email(kind, account.email_address().as_str())
        }
    }
}

/// Queues an email of `kind` for the account, at its address, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[given(expr = "the email {string} is queued for the account")]
#[when(expr = "the email {string} is queued for the account")]
async fn queued_for_the_account(world: &mut KeepingAccounts, kind: String) {
    let email = world.email_for_the_account(&kind);
    world.queue_email(email).await;
}

/// Queues an email asking the account to confirm its address, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[when(expr = "an email is queued for the account")]
async fn an_email_for_the_account(world: &mut KeepingAccounts) {
    let email = world.email_for_the_account("Email.ConfirmAddress");
    world.queue_email(email).await;
}

/// Queues an email of `kind` for the account with the link `link`, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[when(expr = "the email {string} is queued for the account with the link {string}")]
async fn queued_for_the_account_with_a_link(
    world: &mut KeepingAccounts,
    kind: String,
    link: String,
) {
    let mut email = world.email_for_the_account(&kind);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

// Each numbered in what fills it, in the order it was queued, so that the order it is listed or
// written in can be read off it.
/// Queues `count` emails to `to`, one after another.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(
    expr = "{int} emails have been queued for {string}, one after another, due at the same moment"
)]
async fn many_queued(world: &mut KeepingAccounts, count: usize, to: String) {
    for number in 1..=count {
        let mut email = world.email("Email.ConfirmAddress", &to);
        email.fill.insert("number".to_owned(), number.to_string());
        world.queue_email(email).await;
        world.queued_in_order.push(number.to_string());
    }
}

/// Alters one letter of what the queue keeps sealed of its one email, where the queue cannot see.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be reached or does not take the change,
/// the queue does not hold exactly one email, what is kept is shorter than five bytes, or the
/// letter changed is not one byte.
#[given(expr = "what is kept of the email has been altered in the database")]
async fn the_email_is_altered(world: &mut KeepingAccounts) {
    let database = world.database();
    let mut connection = database.connect().await;
    let rows = sqlx::query("select id, sealed from email_queue")
        .fetch_all(&mut connection)
        .await
        .expect("the queue");
    assert_eq!(
        rows.len(),
        1,
        "The queue holds {} emails, not the one to alter.",
        rows.len()
    );
    let id: String = rows[0].get("id");
    let sealed: String = rows[0].get("sealed");
    let at = sealed.len() - 5;
    let changed = if &sealed[at..=at] == "A" { "B" } else { "A" };
    let altered = format!("{}{changed}{}", &sealed[..at], &sealed[at + 1..]);
    sqlx::query("update email_queue set sealed = $2 where id = $1")
        .bind(id)
        .bind(altered)
        .execute(&mut connection)
        .await
        .expect("altered");
}

#[given(expr = "sending will fail")]
fn sending_will_fail(world: &mut KeepingAccounts) {
    world.sender.failing.store(true, Ordering::Relaxed);
}

#[given(expr = "sending will succeed")]
fn sending_will_succeed(world: &mut KeepingAccounts) {
    world.sender.failing.store(false, Ordering::Relaxed);
}

#[given(expr = "the writer cannot write it")]
fn the_writer_cannot(world: &mut KeepingAccounts) {
    world.writer.cannot.store(true, Ordering::Relaxed);
}

/// Sends every email due at the scenario's moment, keeping the code of a failure.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[given(expr = "what is queued is sent")]
#[when(expr = "what is queued is sent")]
async fn what_is_queued_is_sent(world: &mut KeepingAccounts) {
    world.send_at(world.moment()).await;
}

/// Sends every email due at the scenario's moment, keeping the code of a failure.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[when(expr = "what is queued is sent with the new site's key")]
async fn sent_with_the_new_key(world: &mut KeepingAccounts) {
    world.send_at(world.moment()).await;
}

/// Sends every email due at `at`, keeping the code of a failure.
///
/// # Panics
///
/// Where `at` is not a moment, or nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[given(expr = "what is queued is sent at {string}")]
#[when(expr = "what is queued is sent at {string}")]
async fn sent_at(world: &mut KeepingAccounts, at: String) {
    world.send_at(moment(&at)).await;
}

// The second begins once the first is part way through sending, after it has taken the email and
// before it has taken it out of the queue, which is when two senders could both take it.
/// Sends every email due at the scenario's moment with two senders at once.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or either sender fails.
#[when(expr = "what is queued is sent by two senders at once")]
async fn two_senders(world: &mut KeepingAccounts) {
    let queue = Arc::clone(&world.keeping().queue);
    let at = world.moment();
    let second = async {
        world.sender.started.notified().await;
        queue.send_due(at).await
    };
    let (first, second) = tokio::join!(queue.send_due(at), second);
    first.expect("sent");
    second.expect("sent");
}

/// Tries sending the queue's one email `times` times, each as soon as it is due.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, the email is given up before it has been tried
/// `times` times, or nothing keeps accounts yet, or the queue cannot be read.
#[given(expr = "sending the email has been tried {int} times, each as soon as it was due")]
#[when(expr = "sending the email has been tried {int} times, each as soon as it was due")]
async fn tried_times(world: &mut KeepingAccounts, times: usize) {
    for tried in 0..times {
        let email = world.the_email().await;
        assert!(!email.given_up, "It was given up after {tried} tries.");
        world.send_at(email.due_at).await;
    }
}

/// Lists every email in the queue.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the queue cannot be read.
#[when(expr = "what is queued is listed")]
async fn what_is_listed(world: &mut KeepingAccounts) {
    world.listed = world.emails().await;
}

/// Checks the emails listed are in the order they were queued.
///
/// # Panics
///
/// Where they are listed in another order.
#[then(expr = "the emails are listed in the order they were queued")]
fn listed_in_order(world: &mut KeepingAccounts) {
    let numbers: Vec<String> = world
        .listed
        .iter()
        .map(|email| {
            email
                .fill
                .as_ref()
                .and_then(|fill| fill.get("number").cloned())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(numbers, world.queued_in_order);
}

/// Checks every email queued was sent, written in the order they were queued.
///
/// # Panics
///
/// Where another number was sent, they were written in another order, or a lock on what was sent or
/// what was asked has been poisoned by a panic while it was held.
#[then(expr = "the emails were sent in the order they were queued")]
fn sent_in_order(world: &mut KeepingAccounts) {
    assert_eq!(world.sent().len(), world.queued_in_order.len());
    let numbers: Vec<String> = world
        .asked()
        .iter()
        .map(|email| email.fill.get("number").cloned().unwrap_or_default())
        .collect();
    assert_eq!(numbers, world.queued_in_order);
}

/// Checks an email of `kind` to `to` is in the queue.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or no such email is in it.
#[then(expr = "the email {string} is queued for {string}")]
async fn the_email_is_queued(world: &mut KeepingAccounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is not queued: {emails:?}"
    );
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent.
/// Checks nothing in the queue is waiting to be sent.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or an email in it has not been
/// given up.
#[then(expr = "nothing is queued to be sent")]
async fn nothing_is_queued(world: &mut KeepingAccounts) {
    let waiting: Vec<QueuedEmail> = world
        .emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    assert!(
        waiting.is_empty(),
        "Something is queued to be sent: {waiting:?}"
    );
}

/// Checks the queue holds `count` emails.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or it holds another number.
#[then(expr = "the queue holds {int} email(s)")]
async fn the_queue_holds(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(world.emails().await.len(), count);
}

/// Checks `to` was sent an email, and the writer was asked to write `kind`.
///
/// # Panics
///
/// Where `to` was sent nothing, the writer was not asked to write `kind`, or a lock on what was
/// sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} was sent the email {string}")]
fn was_sent_the_email(world: &mut KeepingAccounts, to: String, kind: String) {
    let sent = world.sent();
    assert!(
        sent.iter().any(|email| email.to == to),
        "{to} was sent nothing: {sent:?}"
    );
    assert!(
        world.asked().iter().any(|email| email.kind == kind),
        "The writer was not asked to write {kind}."
    );
}

/// Checks `to` was sent `count` emails.
///
/// # Panics
///
/// Where `to` was sent another number, or a lock on what was sent has been poisoned by a panic
/// while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} was sent {int} email(s)")]
fn was_sent_count(world: &mut KeepingAccounts, to: String, count: usize) {
    assert_eq!(
        world.sent().iter().filter(|email| email.to == to).count(),
        count
    );
}

/// Checks the queue holds something, and no row of it holds `words`.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, the queue holds nothing, or a row
/// holds them.
#[then(expr = "no row of the queue contains {string}")]
async fn no_queue_row_contains(world: &mut KeepingAccounts, words: String) {
    let rows = world
        .rows("select row_to_json(email_queue)::text from email_queue")
        .await;
    assert!(!rows.is_empty(), "The queue holds nothing to look in.");
    for row in rows {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

/// Checks the email sent to `to` has replies going to `reply_to`.
///
/// # Panics
///
/// Where nothing was sent to `to`, its replies go elsewhere or nowhere, or a lock on what was sent
/// has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has replies going to {string}")]
fn replies_going_to(world: &mut KeepingAccounts, to: String, reply_to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to.as_deref(), Some(reply_to.as_str()));
}

/// Checks the email sent to `to` has no reply address.
///
/// # Panics
///
/// Where nothing was sent to `to`, it has a reply address, or a lock on what was sent has been
/// poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has no reply address")]
fn no_reply_address(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to, None);
}

/// Checks the email sent to `to` has the subject the writer wrote for the first email it was asked
/// to write.
///
/// # Panics
///
/// Where nothing was sent to `to`, the writer was asked nothing, the subject is another, or
/// a lock on what was sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has the subject the writer wrote")]
fn the_subject(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    let asked = world.asked().into_iter().next().expect("asked");
    assert_eq!(sent.subject, format!("The subject of {}", asked.kind));
}

/// Checks the email sent to `to` has the body the writer wrote for the first email it was asked to
/// write.
///
/// # Panics
///
/// Where nothing was sent to `to`, the writer was asked nothing, the body is another, or a lock on
/// what was sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has the body the writer wrote")]
fn the_body(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    let asked = world.asked().into_iter().next().expect("asked");
    assert_eq!(
        sent.body,
        format!("The body of {}, {:?}", asked.kind, asked.fill)
    );
}

/// Checks the writer was asked to write an email of `kind`.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was asked to write {string}")]
fn asked_to_write(world: &mut KeepingAccounts, kind: String) {
    assert!(world.asked().iter().any(|email| email.kind == kind));
}

/// Checks the writer was asked to write an email in `language`.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was asked to write it in {string}")]
fn asked_in(world: &mut KeepingAccounts, language: String) {
    assert!(world.asked().iter().any(|email| email.language == language));
}

/// Checks the writer was given `link` to fill an email with.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was given the link {string}")]
fn given_the_link(world: &mut KeepingAccounts, link: String) {
    assert!(
        world
            .asked()
            .iter()
            .any(|email| email.fill.get("link") == Some(&link))
    );
}

/// Checks sending the queue's one email has been tried `times` times.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, the queue cannot be
/// read, or it has been tried another number of times.
#[then(expr = "sending the email has been tried {int} time(s)")]
async fn tried(world: &mut KeepingAccounts, times: i32) {
    assert_eq!(world.the_email().await.tries, times);
}

/// Checks the queue's one email is to `to`, and sending it has been tried `times` times.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, the queue cannot be
/// read, or the email is to someone else or has been tried another number of times.
#[then(expr = "sending the email to {string} has been tried {int} time(s)")]
async fn tried_to(world: &mut KeepingAccounts, to: String, times: i32) {
    let email = world.the_email().await;
    assert_eq!(email.to.as_deref(), Some(to.as_str()));
    assert_eq!(email.tries, times);
}

/// Checks the queue's one email is due again `minutes` minutes after it was last tried.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, or the queue cannot
/// be read, the email has not been tried, or it is due at another moment.
#[then(expr = "the email is due again {int} minute(s) after it last failed")]
async fn due_again(world: &mut KeepingAccounts, minutes: i64) {
    let email = world.the_email().await;
    let last = email.last_tried_at.expect("It has not been tried.");
    assert_eq!(
        email.due_at.to_millis() - last.to_millis(),
        minutes * 60_000
    );
}

/// Checks exactly one email of `kind` to `to` is in the queue, given up.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or there is not exactly one such
/// email given up.
#[then(expr = "the email {string} for {string} is given up")]
async fn given_up(world: &mut KeepingAccounts, kind: String, to: String) {
    let emails = world.emails().await;
    let given_up = emails
        .iter()
        .filter(|email| {
            email.given_up && email.kind == kind && email.to.as_deref() == Some(to.as_str())
        })
        .count();
    assert_eq!(given_up, 1, "{kind} for {to} is not given up: {emails:?}");
}

// What the later scenarios ask ------------------------------------------------------

/// Appends the same account's registering twice, each as the first event of its stream, in a
/// request of its own, both underway at once, and keeps how each was answered.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says. Otherwise never
/// in practice: only where `Account::register` does, and it says why it does not.
#[when(expr = "two appends each register the same account at once")]
async fn two_appends_register_at_once(world: &mut KeepingAccounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::new("someone@example.com").expect("an email address");
    let events = Account::register(
        id.clone(),
        &address,
        &world.hash("someone@example.com"),
        world.moment(),
    )
    .recorded()
    .to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let unit_of_work = world.unit_of_work();
    let append = || async {
        unit_of_work
            .in_transaction(|| async { projecting.append_events(id.value(), 0, &events).await })
            .await
    };
    let (first, second) = tokio::join!(append(), append());
    world.outcomes = vec![
        first.err().map(|failure| code_of(&failure)),
        second.err().map(|failure| code_of(&failure)),
    ];
}

/// Checks exactly one of the two appends was refused, with `code`.
///
/// # Panics
///
/// Where neither or both were refused, or one was refused with another code.
#[then(expr = "one of them is refused with {string}")]
fn one_is_refused_with(world: &mut KeepingAccounts, code: String) {
    let refused: Vec<&Option<String>> = world
        .outcomes
        .iter()
        .filter(|outcome| outcome.is_some())
        .collect();
    assert_eq!(
        refused,
        [&Some(code)],
        "They were answered {:?}.",
        world.outcomes
    );
}

/// Checks exactly one of the two appends was kept.
///
/// # Panics
///
/// Where neither or both were kept.
#[then(expr = "the other is kept")]
fn the_other_is_kept(world: &mut KeepingAccounts) {
    assert_eq!(
        world
            .outcomes
            .iter()
            .filter(|outcome| outcome.is_none())
            .count(),
        1,
        "They were answered {:?}.",
        world.outcomes
    );
}

/// Forgets the account, appending its forgetting expecting its stream to be one event further on
/// than it is, and keeps the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the account cannot be read
/// back. Otherwise never in practice: only where `Account::forget` does, and it says why it does
/// not.
#[when(expr = "the account is forgotten expecting its stream to have been added to")]
async fn forgotten_expecting_more(world: &mut KeepingAccounts) {
    let mut account = world.the_account().await;
    account.forget(world.moment());
    let id = account.id().clone();
    let expected = account.expected_version() + 1;
    let events = account.recorded().to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let outcome = world
        .request(|| async {
            projecting
                .append_events(id.value(), expected, &events)
                .await
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Checks every event kept of the account is kept exactly as it was noted.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event is kept differently.
#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert_eq!(world.events_of(&id).await, world.noted);
}

/// Checks the account's key is not marked as forgotten.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// the account has no key, or it is marked as forgotten.
#[then(expr = "the account's key is not marked as forgotten")]
async fn key_not_forgotten(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    let forgotten: bool =
        sqlx::query_scalar("select forgotten from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_one(&mut database.connect().await)
            .await
            .expect("the key");
    assert!(!forgotten, "The account's key is marked as forgotten.");
}

// Recorded and held, so that what is recorded next is kept in the same append.
impl KeepingAccounts {
    /// The account being recorded on and held, or the account read back afresh where none is held.
    ///
    /// # Panics
    ///
    /// Where none is held, as `the_account` does: where no account has been registered, where
    /// nothing keeps accounts yet, or where the account cannot be read back.
    async fn holding(&mut self) -> Account {
        match self.holding.take() {
            Some(account) => account,
            None => self.the_account().await,
        }
    }
}

/// Changes the account's name to `name`, holding the change to be kept with what follows.
///
/// # Panics
///
/// Where `name` is not a person's name, the account refuses it, or, where no account is held, no
/// account has been registered, nothing keeps accounts yet, or the account cannot be read back.
/// Otherwise never in practice: only where `Account::change_name` does, and it says why it does
/// not.
#[given(expr = "the account's name is changed to {string}, not yet kept")]
async fn renamed_not_kept(world: &mut KeepingAccounts, name: String) {
    let mut account = world.holding().await;
    let name = PersonName::new(&name).expect("a name");
    account.change_name(&name, world.moment()).expect("renamed");
    world.holding = Some(account);
}

/// Forgets the account, holding the forgetting to be kept with what follows.
///
/// # Panics
///
/// Where no account is held and none can be read back: no account has been registered, nothing
/// keeps accounts yet, or the account cannot be read back. Otherwise never in practice: only where
/// `Account::forget` does, and it says why it does not.
#[given(expr = "the account is forgotten, not yet kept")]
async fn forgotten_not_kept(world: &mut KeepingAccounts) {
    let mut account = world.holding().await;
    account.forget(world.moment());
    world.holding = Some(account);
}

/// Keeps everything the account held recorded, in one append.
///
/// # Panics
///
/// Where the account has recorded nothing to keep, or nothing keeps accounts yet.
#[when(expr = "what the account recorded is kept")]
async fn what_was_recorded_is_kept(world: &mut KeepingAccounts) {
    let account = world
        .holding
        .take()
        .expect("The account has recorded nothing to keep.");
    world.keep(account, None).await;
}

/// Deletes the account's key, straight from the key store's table.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// reached or does not take the deletion.
#[given(expr = "the account's key is deleted")]
async fn the_key_is_deleted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    sqlx::query("delete from account_keys where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

// Marked forgotten where nothing else is done, as no forgetting the site does leaves it: what is
// asked is what sending does with an email whose account can no longer be written to.
/// Marks the account's key as forgotten, straight in the key store's table.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// reached or does not take the change.
#[given(expr = "the account's key is marked as forgotten, its emails left in the queue")]
async fn key_marked_forgotten(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    sqlx::query("update account_keys set forgotten = true where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("marked");
}

/// Reserves `address` for a new account, of which nothing is kept yet.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `address` is not an email address, or the read
/// model refuses to reserve it.
#[given(expr = "the address {string} is reserved for a new account")]
async fn reserved_for_a_new_account(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let id = AccountId::mint();
    let by_address = world.by_address();
    let reserved = EmailAddress::new(&address).expect("an email address");
    world
        .request(|| async { by_address.reserve(&reserved, &id).await })
        .await
        .expect("reserved");
    world.reserved = Some(id);
}

/// Brings the account `address` was reserved for over in the import, and keeps it.
///
/// # Panics
///
/// Where no address was reserved, `address` is not an email address, or nothing keeps accounts yet.
/// Otherwise never in practice: only where `Account::bring_over` does, and it says why it does not.
#[given(expr = "that account is brought over by the import at {string}")]
async fn that_account_brought_over(world: &mut KeepingAccounts, address: String) {
    let id = world.reserved.clone().expect("No address was reserved.");
    let account = Account::bring_over(
        id,
        &PersonName::new("Sam Someone").expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        "the imported hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

// What the account's change of name says, read back with its key: what was kept, and not what was
// asked for, since the two differ only where the change was kept as forgotten.
/// Checks the account's change of name reads back as `name`.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, its events cannot be read
/// back, it has no change of name, or the change reads back as another name.
#[then(expr = "the change of name reads back as {string}")]
async fn the_change_of_name_reads_back_as(world: &mut KeepingAccounts, name: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.events(id.value()).await })
        .await
        .expect("read back");
    let changed = events
        .iter()
        .find_map(|event| match event {
            Event::NameChanged(changed) => Some(changed.name.clone()),
            _ => None,
        })
        .expect("a change of name");
    assert_eq!(changed, name);
}

// A key made for the account and nothing else: what something gone wrong would leave.
/// Makes a key for the account `id`, of which nothing else is kept, and notes it.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `id` is not an account's id, the key store
/// refuses to make the key, or it cannot then be read.
#[given(expr = "a key was made for the account {string}")]
async fn a_key_left_behind(world: &mut KeepingAccounts, id: String) {
    world.ensure().await;
    let id = AccountId::from_str(&id).expect("an account's id");
    let keys = Arc::clone(&world.keeping().keys);
    world
        .request(|| async { keys.make_for(id.value()).await })
        .await
        .expect("made");
    let kept = world.kept_key_of(&id).await.expect("the key made");
    world.key_made_before = Some((id, kept));
}

/// Checks the key kept for the account is the one made before.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or
/// another key or none is kept.
#[then(expr = "the account's key is the one made before")]
async fn the_key_made_before(world: &mut KeepingAccounts) {
    let (id, before) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert_eq!(world.kept_key_of(&id).await, Some(before));
}

/// Checks nothing is kept of the events of the account a key was made for.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or its
/// events are kept.
#[then(expr = "nothing is kept of the account's events")]
async fn nothing_kept_of_its_events(world: &mut KeepingAccounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

/// Checks nothing is kept of the events of the account a key was made for.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or its
/// events are kept.
#[given(expr = "nothing is kept of the account")]
async fn nothing_kept_of_the_account(world: &mut KeepingAccounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made for an account.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

/// Checks the last refusal was `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "sending is refused with {string}")]
fn sending_is_refused_with(world: &mut KeepingAccounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "Sending was not refused with it."
    );
}
