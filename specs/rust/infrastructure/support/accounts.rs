// The world and the steps of what keeps accounts: their keys and what is sealed with them, the
// email queue, and the accounts found by their email address. The three features register, confirm,
// move and forget accounts in the same words, and the queue's are written to accounts the keys
// seal, so each step is defined once, here. What stands behind them is the Postgres event store,
// sealing account events with each account's key, on the scenario's database. Included by the steps
// of the three features.
use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use async_trait::async_trait;
use croquetscores_application::breached_passwords::BreachedPasswords;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::email_writer::{EmailToWrite, EmailWriter, WrittenEmail};
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::{Account, AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::{Event, Kind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::account_event_sealing::{AccountEventSealing, PERSONAL};
use croquetscores_infrastructure::account_keys::AccountKeys;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::postgres_email_queue::{PostgresEmailQueue, QueuedEmail};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::database::ScenarioDatabase;

// The moment a scenario that names none is at.
const THE_MOMENT: &str = "2026-09-19T10:00:00.000Z";

// The features write a moment as the old site's tests do, without the milliseconds.
pub fn moment(written: &str) -> ReadOnlyDate {
    let written = if written.ends_with(".000Z") {
        written.to_owned()
    } else {
        written.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_iso_string(&written).expect("a moment")
}

pub fn a_key() -> String {
    AccountId::mint().uuid().to_owned()
}

pub fn code_of(failure: &Failure) -> String {
    failure
        .downcast_ref::<Refused>()
        .map_or_else(|| format!("{failure}"), |refused| refused.code().to_owned())
}

// A writer that writes every email by its kind, or cannot write any, and remembers what it was
// asked to write.
#[derive(Debug, Default)]
pub struct RecordingWriter {
    asked: Mutex<Vec<EmailToWrite>>,
    cannot: AtomicBool,
}

impl EmailWriter for RecordingWriter {
    fn write(&self, email: &EmailToWrite) -> Result<WrittenEmail, Failure> {
        if self.cannot.load(Ordering::Relaxed) {
            return Err("The writer cannot write it.".into());
        }
        self.asked
            .lock()
            .expect("what it was asked")
            .push(email.clone());
        Ok(WrittenEmail {
            subject: format!("The subject of {}", email.kind),
            body: format!("The body of {}, {:?}", email.kind, email.fill),
        })
    }
}

// A sender that sends, or fails to, as the scenario says, and remembers what it sent.
#[derive(Debug, Default)]
pub struct RecordingSender {
    sent: Mutex<Vec<OutgoingEmail>>,
    failing: AtomicBool,
    // Told each time a sending begins, for the scenario that starts a second sender part way
    // through the first's.
    started: tokio::sync::Notify,
}

#[async_trait]
impl EmailSender for RecordingSender {
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        // A moment spent sending, as any real sender spends one, during which a second sender may
        // look at the queue.
        self.started.notify_one();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        if self.failing.load(Ordering::Relaxed) {
            return Err("Sending failed.".into());
        }
        self.sent.lock().expect("what it sent").push(email);
        Ok(())
    }
}

// A breached password check that knows what the scenario tells it, and remembers what it was asked,
// for confirming's scenarios. Of its own rather than Have I Been Pwned's fake: what is asked of the
// service is specified with the service, and what confirming's scenarios ask is only whether it was
// asked and about what.
#[derive(Debug, Default)]
pub struct KnownBreaches {
    pub known: Mutex<Vec<String>>,
    pub asked: Mutex<Vec<String>>,
    // Where the scenario says so, what every asking waits at until the others have asked, so that
    // confirmations sent at once have all read before any of them writes.
    pub held: Mutex<Option<Arc<tokio::sync::Barrier>>>,
    // Where the scenario says so, what is done to an account, in a request of its own, while the
    // next password is asked about.
    pub meanwhile: Opaque<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl BreachedPasswords for KnownBreaches {
    async fn is_breached(&self, password: &str) -> Result<bool, Failure> {
        self.asked
            .lock()
            .expect("what it was asked")
            .push(password.to_owned());
        let held = self.held.lock().expect("what holds it").clone();
        if let Some(held) = held {
            wait_for_the_other(&held).await?;
        }
        let meanwhile = self.meanwhile.0.lock().expect("what is done").take();
        if let Some(done) = meanwhile {
            done_meanwhile(done).await?;
        }
        Ok(self
            .known
            .lock()
            .expect("what it knows")
            .iter()
            .any(|known| known == password))
    }
}

// Waits at `barrier` until the other has come to it, or fails where it has not in ten seconds, so
// that a scenario whose other half never comes fails rather than hanging.
pub async fn wait_for_the_other(barrier: &tokio::sync::Barrier) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), barrier.wait())
        .await
        .map(|_| ())
        .map_err(|_| "The other never came.".into())
}

// The first loads of the account confirming makes, taken in pairs, so that two confirmations sent
// at once have both read the account before either goes on, in the reading and again in the
// writing. Only the first four: a load after those, judging the link again, has no other to wait
// for.
#[derive(Debug)]
pub struct Pairing {
    pub barrier: tokio::sync::Barrier,
    pub left: std::sync::atomic::AtomicUsize,
}

// What Google says about the reader, as the scenario has told it.
#[derive(Debug, Default, Clone)]
pub struct Google {
    pub subject: String,
    pub email_address: String,
    pub verified: bool,
    pub name: Option<String>,
}

// What the next finding of a Google account does besides finding it.
pub enum GoogleFinding {
    // Finds nothing, as a finding that looked before another signing in had linked it would.
    TooEarly,
    // Finds the account, then has this done to it before the signing in goes on.
    ThenMeanwhile(WhileChecking),
}

impl fmt::Debug for GoogleFinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TooEarly => "TooEarly",
            Self::ThenMeanwhile(_) => "ThenMeanwhile",
        })
    }
}

// Something done to an account while a password is checked, in a request of its own.
pub type WhileChecking = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>;

// Does `done` in a task of its own and waits for it, but no more than ten seconds. What it does
// may wait on a lock the request it is done during holds, while that request waits for it, and
// nothing would ever end that: so a scenario fails rather than hangs.
pub async fn done_meanwhile(done: WhileChecking) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), tokio::spawn(done))
        .await
        .map_err(|_| "What was done meanwhile waited on the request it was done during.")?
        .map_err(|failure| format!("What was done meanwhile failed: {failure}"))?;
    Ok(())
}

// What signing in checks and hashes its passwords with.
pub struct SigningIn {
    // Counts every check, real ones and those against no hash alike.
    pub argon2: Arc<croquetscores_infrastructure::argon2id::Argon2id>,
    pub hasher: Arc<croquetscores_infrastructure::imported_password_hasher::ImportedPasswordHasher>,
    pub while_checking: Arc<Mutex<Option<WhileChecking>>>,
}

// A setting of a new password, as it was sent, so that the same setting can be sent again.
#[derive(Debug, Clone)]
pub struct Setting {
    pub request_id: String,
    pub link: String,
    pub password: String,
    pub confirmation: String,
}

// The passwords a change of password is given.
#[derive(Debug, Default, Clone)]
pub struct Changing {
    pub current: Option<String>,
    pub new: Option<String>,
    pub confirmed: Option<String>,
}

// A confirmation a scenario is building, before it is submitted. The request id is minted once, so
// that submitting the same confirmation again submits the same id, which is the whole of what
// "again" means.
#[derive(Debug, Clone)]
pub struct Building {
    pub request_id: String,
    pub link: String,
    pub name: String,
    pub password: String,
    pub password_confirmation: String,
}

// Confirming's, in support/confirming.rs: the address whose emails "that email" means, the link the
// scenario has hold of, the confirmation it is building, how each submission was answered, and
// what each asking what a link is worth answered.
#[derive(Debug, Default)]
pub struct Confirmations {
    pub address_in_hand: Option<String>,
    pub link_in_hand: Option<String>,
    pub building: Option<Building>,
    pub built: Vec<Building>,
    pub outcomes: Vec<Option<String>>,
    pub worths: Vec<String>,
    // The askings', in support/sending_again.rs and beside it: the account taken hold of before it
    // was forgotten, since it is no longer found by its address after; the website an asking is
    // from; and the last asking, its request id and what it asked about, an account or an
    // address, for the asking sent again.
    pub held: Option<String>,
    pub asking_from: Option<String>,
    pub asking: Option<(String, String)>,
    // What the next finding of an account by its address does to it once it is found.
    pub address_finding: Opaque<Arc<Mutex<Option<WhileChecking>>>>,
    pub pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}

// The read model, shared by the projecting store and the steps that ask it.
struct Shared(Arc<AccountsByEmailAddress>);

#[async_trait]
impl Projection<Event> for Shared {
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

// The Google accounts' read model, shared the same way.
struct SharedGoogle(
    Arc<croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount>,
);

#[async_trait]
impl Projection<Event> for SharedGoogle {
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

pub type Store = PostgresEventStore<SiteEvents>;

// Everything that keeps accounts, made over one site's key. Made again when a scenario changes it.
pub struct Keeping {
    pub site_key: String,
    pub keys: Arc<AccountKeys>,
    pub store: Arc<Store>,
    pub projecting: Arc<ProjectingEventStore<Store>>,
    pub queue: Arc<PostgresEmailQueue>,
}

// What a field holds is shown as what it is, since what it holds cannot be.
pub struct Opaque<T>(pub T);

impl<T: Default> Default for Opaque<T> {
    fn default() -> Self {
        Self(T::default())
    }
}

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("..")
    }
}

#[derive(Debug, Default, World)]
pub struct Accounts {
    pub database: Option<ScenarioDatabase>,
    pub unit_of_work: Option<Arc<UnitOfWork>>,
    pub hasher: Option<Arc<KeyedEmailAddressHasher>>,
    pub by_address: Option<Arc<AccountsByEmailAddress>>,
    pub writer: Arc<RecordingWriter>,
    pub sender: Arc<RecordingSender>,
    pub keeping: Option<Opaque<Keeping>>,
    // What the scenario said the moment is, if it said.
    pub now: Option<ReadOnlyDate>,
    // Every account kept, in the order it was first kept, and by the address it was registered at.
    pub kept: Vec<AccountId>,
    pub registered_at: Vec<(String, Vec<AccountId>)>,
    // The account the scenario is doing things to.
    pub account: Option<Account>,
    // What reading accounts back found, in the order they were read, or how it was refused.
    pub read: Vec<Account>,
    // The code of the last refusal, or the words of the last failure.
    pub failure: Option<String>,
    pub found: Option<Option<AccountId>>,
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
    // Registering, in support/registering.rs: the application's mediator, the registrations a
    // scenario has written and how each sending of one was answered, the rules the last refusal
    // named, and whether recording an account will fail.
    pub mediator: Option<croquetscores_application::mediator::Mediator>,
    pub registrations: Vec<(String, String)>,
    pub outcomes: Vec<Option<String>>,
    pub broken: Vec<croquetscores_application::broken_rule::BrokenRule>,
    pub rules_checked: usize,
    pub refusing: Arc<AtomicBool>,
    // The account an address was reserved for, before anything was kept of it.
    pub reserved: Option<AccountId>,
    // The account a scenario is recording things on, before they are kept together.
    pub holding: Option<Account>,
    // A key made for an account nothing was kept of, as it was kept then.
    pub key_made_before: Option<(AccountId, Vec<u8>)>,
    // What registering and confirming share: the site's links, which one makes and the other reads,
    // and the validation both are asked through.
    pub links: Option<Opaque<Arc<dyn croquetscores_application::links::Links>>>,
    pub validation: Option<croquetscores_application::validation_behaviour::ValidationBehaviour>,
    pub breaches: Arc<KnownBreaches>,
    pub confirmations: Confirmations,
    // Signing in's, in support/signing_in.rs: what checks and hashes its passwords, the argon2
    // counting every check among them, and what is done while the next password is checked; the
    // signings in waiting to be sent at once; and the account each signing in was answered with,
    // or nothing where it was refused.
    pub signing_in: Option<Opaque<SigningIn>>,
    pub waiting: Vec<(String, String)>,
    pub answers: Vec<Option<AccountId>>,
    pub old_site_passwords: Vec<(String, String)>,
    // Setting a new password's, in support/setting_new_password.rs: the last setting sent, for the
    // same setting sent again.
    pub setting: Option<Setting>,
    // What the next setting carries besides its password, where the scenario said.
    pub next_confirmation: Option<String>,
    pub next_request_id: Option<String>,
    // Changing a password's, in support/changing_password.rs: the passwords the scenario gave.
    pub changing: Changing,
    // Changing a name's, in support/changing_name.rs: the name the scenario gave.
    pub new_name: Option<String>,
    pub events_before: usize,
    // Signing in with Google's, in support/signing_in_with_google.rs: the accounts found by their
    // Google account, what Google says about the reader, how many signings in with Google wait to
    // be sent at once, and what the next finding of a Google account does besides.
    pub by_google: Option<
        Arc<croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount>,
    >,
    pub google: Google,
    pub google_waiting: usize,
    pub google_finding: Arc<Mutex<Option<GoogleFinding>>>,
    // The read model of accounts_by_google_account.feature, with the key it names.
    pub keyed_google: Option<
        Opaque<
            Arc<croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount>,
        >,
    >,
}

impl Accounts {
    pub fn moment(&self) -> ReadOnlyDate {
        self.now.unwrap_or_else(|| moment(THE_MOMENT))
    }

    pub fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(self.unit_of_work.as_ref().expect("Nothing keeps accounts."))
    }

    pub fn keeping(&self) -> &Keeping {
        &self.keeping.as_ref().expect("Nothing keeps accounts.").0
    }

    pub fn by_address(&self) -> Arc<AccountsByEmailAddress> {
        Arc::clone(self.by_address.as_ref().expect("Nothing keeps accounts."))
    }

    pub fn hash(&self, address: &str) -> String {
        let hasher = self.hasher.as_ref().expect("Nothing keeps accounts.");
        hasher.hash(&EmailAddress::from(address).expect("an email address"))
    }

    // Everything that keeps accounts, on a database of the scenario's own, made the first time
    // anything asks.
    pub async fn ensure(&mut self) {
        if self.database.is_some() {
            return;
        }
        let database = ScenarioDatabase::create().await;
        let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
        // One key for addresses and Google accounts, as the site has, each hashing what it hashes
        // with a prefix of its own.
        let address_key = a_key();
        let hasher = Arc::new(KeyedEmailAddressHasher::new(&address_key));
        self.by_google = Some(Arc::new(
            croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount::new(
                Arc::clone(&unit_of_work),
                &address_key,
            ),
        ));
        self.by_address = Some(Arc::new(AccountsByEmailAddress::new(
            Arc::clone(&unit_of_work),
            Arc::clone(&hasher) as Arc<dyn EmailAddressHasher>,
        )));
        self.hasher = Some(hasher);
        self.unit_of_work = Some(unit_of_work);
        self.database = Some(database);
        self.keep_with(&a_key());
    }

    // Keeps accounts with `site_key` from now on: its key store, and the store and queue sealing
    // with it.
    pub fn keep_with(&mut self, site_key: &str) {
        let unit_of_work = self.unit_of_work();
        let keys = Arc::new(
            AccountKeys::new(Arc::clone(&unit_of_work), Some(site_key)).expect("a key store"),
        );
        let sealing = Arc::new(AccountEventSealing::new(
            Arc::clone(&keys),
            Arc::clone(&unit_of_work),
        ));
        let store = Arc::new(PostgresEventStore::sealed(
            Arc::clone(&unit_of_work),
            SiteEvents,
            Arc::clone(&sealing) as _,
        ));
        let projecting = Arc::new(ProjectingEventStore::new(
            PostgresEventStore::sealed(Arc::clone(&unit_of_work), SiteEvents, sealing),
            vec![
                Box::new(Shared(self.by_address())),
                Box::new(SharedGoogle(Arc::clone(
                    self.by_google.as_ref().expect("Nothing keeps accounts."),
                ))),
            ],
        ));
        let queue = Arc::new(PostgresEmailQueue::new(
            unit_of_work,
            Arc::clone(&keys),
            Arc::clone(&self.writer) as _,
            Arc::clone(&self.sender) as _,
            "site@example.com",
        ));
        self.keeping = Some(Opaque(Keeping {
            site_key: site_key.to_owned(),
            keys,
            store,
            projecting,
            queue,
        }));
    }

    // Keeps what `account` recorded, through the read model, as a command would, and notes it among
    // the accounts kept. A refusal is kept for the scenario rather than failing the step.
    pub async fn keep(&mut self, mut account: Account, registered_at: Option<&str>) {
        let id = account.id().clone();
        let expected = account.expected_version();
        let events = account.recorded().to_vec();
        let projecting = Arc::clone(&self.keeping().projecting);
        let outcome = self
            .unit_of_work()
            .in_transaction(|| async {
                projecting
                    .append_events(id.value(), expected, &events)
                    .await
            })
            .await;
        match outcome {
            Ok(()) => {
                let _kept = account.hand_over();
                self.failure = None;
                if !self.kept.contains(&id) {
                    self.kept.push(id.clone());
                    if let Some(address) = registered_at {
                        let comparable = EmailAddress::from(address)
                            .expect("an email address")
                            .comparable();
                        match self
                            .registered_at
                            .iter_mut()
                            .find(|(at, _)| *at == comparable)
                        {
                            Some((_, ids)) => ids.push(id.clone()),
                            None => self.registered_at.push((comparable, vec![id.clone()])),
                        }
                    }
                }
            }
            Err(failure) => self.failure = Some(code_of(&failure)),
        }
        self.account = Some(account);
    }

    pub async fn register(&mut self, address: &str, id: AccountId) {
        self.ensure().await;
        let at = self.moment();
        let account = Account::register(
            id,
            &EmailAddress::from(address).expect("an email address"),
            &self.hash(address),
            at,
        );
        self.keep(account, Some(address)).await;
    }

    // The account the scenario is doing things to, read back afresh, as a command would load it.
    pub async fn the_account(&mut self) -> Account {
        let id = self
            .account
            .as_ref()
            .expect("No account has been registered.")
            .id()
            .clone();
        self.read_back(&id).await.expect("read back")
    }

    pub async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        let store = Arc::clone(&self.keeping().store);
        let events = self
            .unit_of_work()
            .in_transaction(|| async { store.get_events(id.value()).await })
            .await?;
        Account::from_stream(id.clone(), &events).map_err(|failure| failure.code().into())
    }

    // The account the scenario is doing things to, changed by `change`, and kept.
    pub async fn change(&mut self, change: impl FnOnce(&mut Account, ReadOnlyDate)) {
        let mut account = self.the_account().await;
        change(&mut account, self.moment());
        self.keep(account, None).await;
    }

    pub fn registered_for(&self, address: &str) -> Vec<AccountId> {
        let comparable = EmailAddress::from(address)
            .expect("an email address")
            .comparable();
        self.registered_at
            .iter()
            .find(|(at, _)| *at == comparable)
            .map(|(_, ids)| ids.clone())
            .unwrap_or_default()
    }

    pub fn kept_at(&self, position: usize) -> AccountId {
        self.kept
            .get(position - 1)
            .cloned()
            .unwrap_or_else(|| panic!("No account was kept {position}th."))
    }

    pub async fn the_account_for(&mut self, address: &str) {
        let id = self
            .registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."));
        let account = self.read_back(&id).await.expect("read back");
        self.account = Some(account);
    }

    pub async fn request<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: std::future::Future<Output = Result<T, Failure>>,
    {
        self.unit_of_work().in_transaction(work).await
    }

    pub async fn rows(&self, sql: &'static str) -> Vec<String> {
        let database = self.database.as_ref().expect("There is no database.");
        sqlx::query_scalar(sql)
            .fetch_all(&mut database.connect().await)
            .await
            .expect("the rows")
    }

    pub async fn events_of(&self, id: &AccountId) -> Vec<(i32, String, Value)> {
        let database = self.database.as_ref().expect("There is no database.");
        sqlx::query("select version, name, data from events where stream_id = $1 order by version")
            .bind(id.value())
            .fetch_all(&mut database.connect().await)
            .await
            .expect("the events")
            .into_iter()
            .map(|row| (row.get("version"), row.get("name"), row.get("data")))
            .collect()
    }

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

    pub async fn emails(&self) -> Vec<QueuedEmail> {
        let queue = Arc::clone(&self.keeping().queue);
        self.request(|| async { queue.emails().await })
            .await
            .expect("the queue")
    }

    pub async fn send_at(&mut self, at: ReadOnlyDate) {
        if let Err(failure) = self.keeping().queue.send_due(at).await {
            self.failure = Some(code_of(&failure));
        }
    }

    pub async fn the_email(&self) -> QueuedEmail {
        let emails = self.emails().await;
        assert_eq!(emails.len(), 1, "The queue holds {} emails.", emails.len());
        emails.into_iter().next().expect("one email")
    }

    pub fn sent(&self) -> Vec<OutgoingEmail> {
        self.sender.sent.lock().expect("what was sent").clone()
    }

    pub fn asked(&self) -> Vec<EmailToWrite> {
        self.writer.asked.lock().expect("what was asked").clone()
    }
}

// Starting -----------------------------------------------------------------

#[given(expr = "the site's key")]
#[given(expr = "an account key store")]
#[given(expr = "an email queue")]
#[given(expr = "the accounts by email address read model, with its key")]
async fn keeping_accounts(world: &mut Accounts) {
    world.ensure().await;
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Accounts, written: String) {
    world.now = Some(moment(&written));
}

// Registering, and what is done to an account ------------------------------

#[given(expr = "an account is registered at {string}")]
#[when(expr = "an account is registered at {string}")]
#[given(expr = "another account is registered at {string}")]
#[when(expr = "another account is registered at {string}")]
#[given(expr = "an account for {string} is registered")]
#[when(expr = "an account for {string} is registered")]
#[given(expr = "another account for {string} is registered")]
#[when(expr = "another account for {string} is registered")]
async fn an_account_is_registered(world: &mut Accounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

#[given(expr = "an account {string} is registered at {string}")]
#[when(expr = "an account {string} is registered at {string}")]
async fn an_account_with_its_id_is_registered(world: &mut Accounts, id: String, address: String) {
    world
        .register(&address, AccountId::read(&id).expect("an account's id"))
        .await;
}

#[given(expr = "an account for {string}")]
async fn an_account_for(world: &mut Accounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

#[given(expr = "an account for {string} is brought over from the old site")]
async fn brought_over(world: &mut Accounts, address: String) {
    world.ensure().await;
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::from("Sam Someone").expect("a name"),
        &EmailAddress::from(&address).expect("an email address"),
        &world.hash(&address),
        "the old site's hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

#[when(expr = "an account is registered expecting its stream to have been added to")]
async fn registered_expecting_more(world: &mut Accounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::from("someone@example.com").expect("an email address");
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

#[given(expr = "the account's email address is confirmed as {string}")]
#[when(expr = "the account's email address is confirmed as {string}")]
async fn confirmed_as(world: &mut Accounts, name: String) {
    let name = PersonName::from(&name).expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

#[given(expr = "the account for {string} confirms its address")]
#[when(expr = "the account for {string} confirms its address")]
async fn the_account_for_confirms(world: &mut Accounts, address: String) {
    world.the_account_for(&address).await;
    let name = PersonName::from("Sam Someone").expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

#[given(expr = "the account's name is changed to {string}")]
#[when(expr = "the account's name is changed to {string}")]
async fn name_changed(world: &mut Accounts, name: String) {
    let name = PersonName::from(&name).expect("a name");
    world
        .change(|account, at| account.change_name(&name, at).expect("renamed"))
        .await;
}

#[given(expr = "moving the account to {string} is asked for, as {string}")]
#[when(expr = "moving the account to {string} is asked for, as {string}")]
async fn moving_asked(world: &mut Accounts, address: String, reference: String) {
    let address = EmailAddress::from(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .ask_to_change_email_address(&address, &reference, at)
                .expect("asked")
        })
        .await;
}

#[given(expr = "the account is moved to {string} with the email address hash {string}")]
#[when(expr = "the account is moved to {string} with the email address hash {string}")]
async fn moved_with_hash(world: &mut Accounts, address: String, hash: String) {
    let address = EmailAddress::from(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .change_email_address(&address, &hash, at)
                .expect("moved")
        })
        .await;
}

#[given(expr = "the account for {string} is moved to {string}")]
#[when(expr = "the account for {string} is moved to {string}")]
async fn the_account_for_is_moved(world: &mut Accounts, from: String, to: String) {
    world.the_account_for(&from).await;
    let hash = world.hash(&to);
    let address = EmailAddress::from(&to).expect("an email address");
    let name = PersonName::from("Sam Someone").expect("a name");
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

#[given(expr = "the Google account {string} is linked to the account")]
#[when(expr = "the Google account {string} is linked to the account")]
async fn google_linked(world: &mut Accounts, subject: String) {
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

#[given(expr = "the account makes a key labelled {string}")]
async fn makes_a_key(world: &mut Accounts, label: String) {
    let label = ApiKeyLabel::from(&label).expect("a label");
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

#[given(expr = "the account is forgotten")]
#[when(expr = "the account is forgotten")]
async fn the_account_is_forgotten(world: &mut Accounts) {
    world.change(|account, at| account.forget(at)).await;
}

#[when(expr = "the first account is forgotten")]
async fn the_first_account_is_forgotten(world: &mut Accounts) {
    let first = world.kept_at(1);
    let account = world.read_back(&first).await.expect("read back");
    world.account = Some(account);
    world.change(|account, at| account.forget(at)).await;
}

#[given(expr = "the account for {string} is forgotten")]
#[when(expr = "the account for {string} is forgotten")]
async fn the_account_for_is_forgotten(world: &mut Accounts, address: String) {
    world.the_account_for(&address).await;
    world.change(|account, at| account.forget(at)).await;
}

// Reading accounts back ------------------------------------------------------

async fn reading(world: &mut Accounts, id: &AccountId) {
    match world.read_back(id).await {
        Ok(account) => world.read.push(account),
        Err(failure) => world.failure = Some(code_of(&failure)),
    }
}

#[when(expr = "the account is read back")]
#[when(expr = "the account is read back with the new site's key")]
async fn the_account_is_read_back(world: &mut Accounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
}

#[when(expr = "the account is read back twice")]
async fn read_back_twice(world: &mut Accounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account has been registered.")
        .id()
        .clone();
    reading(world, &id).await;
    reading(world, &id).await;
}

#[when(expr = "the second account is read back")]
async fn the_second_account_is_read_back(world: &mut Accounts) {
    let second = world.kept_at(2);
    reading(world, &second).await;
}

impl Accounts {
    pub fn last_read(&self) -> &Account {
        self.read
            .last()
            .unwrap_or_else(|| panic!("Nothing was read back: {:?}", self.failure))
    }
}

#[then(expr = "the account is called {string}")]
fn the_account_is_called(world: &mut Accounts, name: String) {
    assert_eq!(
        world.last_read().name().map(PersonName::as_str),
        Some(name.as_str())
    );
}

#[then(expr = "the account is reached at {string}")]
fn the_account_is_reached_at(world: &mut Accounts, address: String) {
    assert_eq!(world.last_read().email_address().as_str(), address);
}

#[then(expr = "the account is linked to the Google account {string}")]
#[then(expr = "the Google account kept for the account is {string}")]
fn the_google_account(world: &mut Accounts, subject: String) {
    assert_eq!(world.last_read().google_subject(), Some(subject.as_str()));
}

#[then(expr = "it is called the same both times")]
fn called_the_same(world: &mut Accounts) {
    assert_eq!(world.read.len(), 2, "It was not read back twice.");
    assert_eq!(world.read[0].name(), world.read[1].name());
}

#[then(expr = "it is reached at the same address both times")]
fn reached_the_same(world: &mut Accounts) {
    assert_eq!(world.read[0].email_address(), world.read[1].email_address());
}

#[then(expr = "reading it is refused with {string}")]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "It was not refused with it."
    );
}

#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
}

// The keys -----------------------------------------------------------------------

impl Accounts {
    pub async fn kept_key_of(&self, id: &AccountId) -> Option<Vec<u8>> {
        let database = self.database.as_ref().expect("There is no database.");
        sqlx::query_scalar("select key from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_optional(&mut database.connect().await)
            .await
            .expect("the account keys")
    }

    // The account's own key, opened with the site's key as the store opens it: the nonce, the tag,
    // then the key, bound to the account.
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

#[then(expr = "the account has a key")]
async fn the_account_has_a_key(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert!(world.kept_key_of(&id).await.is_some(), "It has no key.");
}

#[then(expr = "the two accounts' keys differ")]
async fn the_two_keys_differ(world: &mut Accounts) {
    let (first, second) = (world.kept_at(1), world.kept_at(2));
    assert_ne!(world.key_of(&first).await, world.key_of(&second).await);
}

#[then(expr = "no row of the account key store contains the account's key")]
async fn no_row_holds_the_key(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let key = world.key_of(&id).await;
    let database = world.database.as_ref().expect("There is no database.");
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

#[then(expr = "no key was made")]
async fn no_key_was_made(world: &mut Accounts) {
    assert_eq!(
        world
            .rows("select account_id from account_keys")
            .await
            .len(),
        0
    );
}

#[then(expr = "nothing kept of the account's events contains {string}")]
async fn nothing_kept_contains(world: &mut Accounts, words: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    for (_, _, data) in world.events_of(&id).await {
        assert!(
            !data.to_string().contains(&words),
            "An event holds it: {data}"
        );
    }
}

// What the named event of the account at `position` keeps as its name.
async fn kept_name_of(world: &Accounts, position: usize) -> Value {
    let id = world.kept_at(position);
    world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, name, _)| name == "account-email-address-confirmed")
        .map(|(_, _, data)| data["name"].clone())
        .expect("a confirming")
}

#[then(expr = "what is kept of the two names differs")]
async fn the_two_names_differ(world: &mut Accounts) {
    assert_ne!(kept_name_of(world, 1).await, kept_name_of(world, 2).await);
}

#[when(expr = "{string} is encrypted for the account twice")]
async fn encrypted_twice(world: &mut Accounts, text: String) {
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

#[then(expr = "the two encryptions differ")]
fn the_two_encryptions_differ(world: &mut Accounts) {
    assert_ne!(world.encryptions[0], world.encryptions[1]);
}

// Altering what is kept of the confirming's name of the account at `position`, by writing `name`
// over it, where the store cannot see.
async fn write_name_over(world: &Accounts, position: usize, name: Value) {
    let id = world.kept_at(position);
    let (version, _, mut data) = world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, kind, _)| kind == "account-email-address-confirmed")
        .expect("a confirming");
    data["name"] = name;
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
        .bind(id.value())
        .bind(version)
        .bind(data)
        .execute(&mut database.connect().await)
        .await
        .expect("altered");
}

#[given(expr = "what is kept of the account's name has been altered in the database")]
async fn the_name_is_altered(world: &mut Accounts) {
    let kept = kept_name_of(world, 1).await;
    let text = kept.as_str().expect("a name kept as text").to_owned();
    let at = text.len() - 5;
    let changed = if &text[at..=at] == "A" { "B" } else { "A" };
    let altered = format!("{}{changed}{}", &text[..at], &text[at + 1..]);
    write_name_over(world, 1, Value::String(altered)).await;
}

#[given(
    expr = "what is kept of the first account's name has been copied over the second account's in the database"
)]
async fn the_name_is_copied(world: &mut Accounts) {
    let first = kept_name_of(world, 1).await;
    write_name_over(world, 2, first).await;
}

#[given(expr = "every event is noted")]
async fn every_event_is_noted(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    world.noted = world.events_of(&id).await;
}

#[then(expr = "the account's events are all still kept")]
async fn all_still_kept(world: &mut Accounts) {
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

#[then(expr = "every event that held something personal is kept differently")]
async fn personal_kept_differently(world: &mut Accounts) {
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

#[when(expr = "an account key store is made with no site's key")]
async fn made_with_no_site_key(world: &mut Accounts) {
    world.ensure().await;
    world.failure = AccountKeys::new(world.unit_of_work(), None)
        .err()
        .map(|refused| refused.code().to_owned());
}

#[given(expr = "the account key store is made again with a different site's key")]
fn made_again_with_another_key(world: &mut Accounts) {
    world.keep_with(&a_key());
}

#[when(expr = "the site's key is changed to a new one")]
async fn the_site_key_is_changed(world: &mut Accounts) {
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

#[then(expr = "every event is kept exactly as it was before")]
async fn every_event_as_before(world: &mut Accounts) {
    let ids = world.kept.clone();
    let mut now = Vec::new();
    for id in &ids {
        now.extend(world.events_of(id).await);
    }
    assert_eq!(now, world.noted);
}

// The kinds of account event ---------------------------------------------------

// The kinds of account event that hold nothing personal: no name, no email address and no Google
// account. A kind is added here only after reading what it holds, and one that holds something
// personal is added to what forgetting rewrites, `PERSONAL` in account_event_sealing.rs, instead.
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

// A kind made up for the scenarios, which is only ever what a scenario says of it.
const A_KIND: &str = "account-example-happened";

#[given(expr = "a kind of account event the site knows")]
fn a_kind_the_site_knows(world: &mut Accounts) {
    world.known = vec![A_KIND.to_owned()];
    world.a_kind = Some(A_KIND.to_owned());
}

#[given(expr = "every kind of account event the site knows")]
fn every_kind(world: &mut Accounts) {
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

#[given(expr = "forgetting does not rewrite it")]
fn forgetting_does_not_rewrite_it(world: &mut Accounts) {
    assert!(
        !world
            .rewritten
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "forgetting rewrites it")]
fn forgetting_rewrites_it(world: &mut Accounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.rewritten.push(kind);
}

#[given(expr = "it is not said to hold nothing personal")]
fn not_said_to_hold_nothing(world: &mut Accounts) {
    assert!(
        !world
            .holding_nothing
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "it is said to hold nothing personal")]
fn said_to_hold_nothing(world: &mut Accounts) {
    let kind = world.a_kind.clone().expect("a kind");
    world.holding_nothing.push(kind);
}

#[when(expr = "the kinds of account event are checked")]
fn the_kinds_are_checked(world: &mut Accounts) {
    world.not_accounted_for = Some(
        world
            .known
            .iter()
            .filter(|kind| !world.rewritten.contains(kind) && !world.holding_nothing.contains(kind))
            .cloned()
            .collect(),
    );
}

#[then(expr = "the kind is named as not accounted for")]
fn the_kind_is_named(world: &mut Accounts) {
    assert_eq!(world.not_accounted_for, Some(vec![A_KIND.to_owned()]));
}

#[then(expr = "nothing is named as not accounted for")]
fn nothing_is_named(world: &mut Accounts) {
    assert_eq!(
        world.not_accounted_for,
        Some(Vec::new()),
        "A kind of account event is neither rewritten by forgetting nor said to hold nothing personal. Add it to PERSONAL in account_event_sealing.rs if it holds a name, an email address or a Google account, and to HOLDING_NOTHING_PERSONAL here if not."
    );
}

// Finding accounts by their address ----------------------------------------------

#[when(expr = "the account for {string} is looked for")]
async fn looked_for(world: &mut Accounts, address: String) {
    world.ensure().await;
    let by_address = world.by_address();
    let address = EmailAddress::from(&address).expect("an email address");
    world.found = Some(
        world
            .request(|| async { by_address.find(&address).await })
            .await
            .expect("looked"),
    );
}

#[when(expr = "the confirmed account for {string} is looked for")]
async fn confirmed_looked_for(world: &mut Accounts, address: String) {
    let by_address = world.by_address();
    let address = EmailAddress::from(&address).expect("an email address");
    world.found = Some(
        world
            .request(|| async { by_address.find_confirmed(&address).await })
            .await
            .expect("looked"),
    );
}

#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut Accounts) {
    assert_eq!(
        world.found,
        Some(None),
        "Something was found, or nothing was looked for."
    );
}

#[then(expr = "it is found")]
fn it_is_found(world: &mut Accounts) {
    let first = world
        .registered_at
        .first()
        .and_then(|(_, ids)| ids.first())
        .cloned();
    assert_eq!(world.found.clone().flatten(), first);
}

#[then(expr = "the other account is found")]
fn the_other_is_found(world: &mut Accounts) {
    let other = world
        .registered_at
        .first()
        .and_then(|(_, ids)| ids.get(1))
        .cloned();
    assert_eq!(world.found.clone().flatten(), other);
}

#[then(expr = "the read model holds {int} row(s)")]
async fn the_read_model_holds(world: &mut Accounts, count: usize) {
    assert_eq!(
        world
            .rows("select account_id from accounts_by_email_address")
            .await
            .len(),
        count
    );
}

#[then(expr = "the read model holds no address hash")]
async fn holds_no_hash(world: &mut Accounts) {
    let held = world
        .rows(
            "select account_id from accounts_by_email_address where email_address_hash is not null",
        )
        .await;
    assert!(held.is_empty());
}

async fn rows_as_text(world: &Accounts) -> Vec<String> {
    world
        .rows("select row_to_json(accounts_by_email_address)::text from accounts_by_email_address")
        .await
}

#[then(expr = "no row of the read model contains {string}")]
async fn no_row_contains(world: &mut Accounts, words: String) {
    for row in rows_as_text(world).await {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

#[then(expr = "no row of the read model contains the SHA-256 of {string}")]
async fn no_row_contains_the_sha256(world: &mut Accounts, words: String) {
    let plain = hex::encode(Sha256::digest(words.as_bytes()));
    for row in rows_as_text(world).await {
        assert!(!row.contains(&plain), "A row holds it: {row}");
    }
}

// The first event of `kind` of the first account kept, projected again by itself.
async fn projected_again(world: &mut Accounts, kind: &str) {
    let first = world.kept_at(1);
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.get_events(first.value()).await })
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

#[when(expr = "its registering is projected again")]
async fn registering_again(world: &mut Accounts) {
    projected_again(world, "account-registered").await;
}

#[when(expr = "its confirming is projected again")]
async fn confirming_again(world: &mut Accounts) {
    projected_again(world, "account-email-address-confirmed").await;
}

#[when(expr = "its forgetting is projected again")]
async fn forgetting_again(world: &mut Accounts) {
    projected_again(world, "account-forgotten").await;
}

#[when(expr = "its move is projected again")]
async fn move_again(world: &mut Accounts) {
    projected_again(world, "account-email-address-changed").await;
}

#[given(expr = "every account's key is deleted")]
async fn every_key_is_deleted(world: &mut Accounts) {
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query("delete from account_keys")
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

// Rebuilt as rebuilding the read models does: emptied, then each account's stream in turn, in the
// order given.
async fn rebuild(world: &mut Accounts, streams: Vec<AccountId>) {
    let by_address = world.by_address();
    let store = Arc::clone(&world.keeping().store);
    let outcome = world
        .request(|| async {
            by_address.clear().await?;
            for stream in &streams {
                let events = store.get_events(stream.value()).await?;
                by_address
                    .rebuild_from_stream(stream.value(), &events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut Accounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

#[when(expr = "the read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut Accounts) {
    let streams = world.kept.iter().rev().cloned().collect();
    rebuild(world, streams).await;
}

#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It failed.");
}

// The queue -------------------------------------------------------------------------

#[given(expr = "a command that queues the email {string} for {string}")]
fn a_command_that_queues(world: &mut Accounts, kind: String, to: String) {
    world.command = Some((kind, to, false));
}

#[given(expr = "the command fails after queueing it")]
fn the_command_fails(world: &mut Accounts) {
    world.command.as_mut().expect("There is no command.").2 = true;
}

#[when(expr = "the command is sent")]
async fn the_command_is_sent(world: &mut Accounts) {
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

#[given(expr = "the email {string} has been queued for {string}")]
#[when(expr = "the email {string} has been queued for {string}")]
#[given(expr = "the email {string} is queued for {string}")]
#[when(expr = "the email {string} is queued for {string}")]
async fn queued_for(world: &mut Accounts, kind: String, to: String) {
    let email = world.email(&kind, &to);
    world.queue_email(email).await;
}

#[given(expr = "the email {string} is queued for {string} at {string}")]
#[when(expr = "the email {string} is queued for {string} at {string}")]
async fn queued_for_at(world: &mut Accounts, kind: String, to: String, at: String) {
    let email = EmailToQueue {
        queued_at: moment(&at),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

#[given(
    expr = "the email {string} is queued for {string} at {string} with a link that works until {string}"
)]
async fn queued_with_a_link_until(
    world: &mut Accounts,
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

#[given(expr = "the email {string} is queued for {string} in {string}")]
#[when(expr = "the email {string} is queued for {string} in {string}")]
async fn queued_in(world: &mut Accounts, kind: String, to: String, language: String) {
    let email = EmailToQueue {
        language,
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

#[given(expr = "the email {string} is queued for {string} with replies to {string}")]
#[when(expr = "the email {string} is queued for {string} with replies to {string}")]
async fn queued_with_replies(world: &mut Accounts, kind: String, to: String, reply_to: String) {
    let email = EmailToQueue {
        reply_to: Some(reply_to),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

#[given(expr = "the email {string} is queued for {string} with the link {string}")]
#[when(expr = "the email {string} is queued for {string} with the link {string}")]
async fn queued_with_the_link(world: &mut Accounts, kind: String, to: String, link: String) {
    let mut email = world.email(&kind, &to);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

impl Accounts {
    pub fn email_for_the_account(&self, kind: &str) -> EmailToQueue {
        let account = self.account.as_ref().expect("No account.");
        EmailToQueue {
            account: Some(account.id().clone()),
            ..self.email(kind, account.email_address().as_str())
        }
    }
}

#[given(expr = "the email {string} is queued for the account")]
#[when(expr = "the email {string} is queued for the account")]
async fn queued_for_the_account(world: &mut Accounts, kind: String) {
    let email = world.email_for_the_account(&kind);
    world.queue_email(email).await;
}

#[when(expr = "an email is queued for the account")]
async fn an_email_for_the_account(world: &mut Accounts) {
    let email = world.email_for_the_account("Email.ConfirmAddress");
    world.queue_email(email).await;
}

#[when(expr = "the email {string} is queued for the account with the link {string}")]
async fn queued_for_the_account_with_a_link(world: &mut Accounts, kind: String, link: String) {
    let mut email = world.email_for_the_account(&kind);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

// Each numbered in what fills it, in the order it was queued, so that the order it is listed or
// written in can be read off it.
#[given(
    expr = "{int} emails have been queued for {string}, one after another, due at the same moment"
)]
async fn many_queued(world: &mut Accounts, count: usize, to: String) {
    for number in 1..=count {
        let mut email = world.email("Email.ConfirmAddress", &to);
        email.fill.insert("number".to_owned(), number.to_string());
        world.queue_email(email).await;
        world.queued_in_order.push(number.to_string());
    }
}

#[given(expr = "what is kept of the email has been altered in the database")]
async fn the_email_is_altered(world: &mut Accounts) {
    let database = world.database.as_ref().expect("There is no database.");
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
fn sending_will_fail(world: &mut Accounts) {
    world.sender.failing.store(true, Ordering::Relaxed);
}

#[given(expr = "sending will succeed")]
fn sending_will_succeed(world: &mut Accounts) {
    world.sender.failing.store(false, Ordering::Relaxed);
}

#[given(expr = "the writer cannot write it")]
fn the_writer_cannot(world: &mut Accounts) {
    world.writer.cannot.store(true, Ordering::Relaxed);
}

#[given(expr = "what is queued is sent")]
#[when(expr = "what is queued is sent")]
async fn what_is_queued_is_sent(world: &mut Accounts) {
    world.send_at(world.moment()).await;
}

#[when(expr = "what is queued is sent with the new site's key")]
async fn sent_with_the_new_key(world: &mut Accounts) {
    world.send_at(world.moment()).await;
}

#[given(expr = "what is queued is sent at {string}")]
#[when(expr = "what is queued is sent at {string}")]
async fn sent_at(world: &mut Accounts, at: String) {
    world.send_at(moment(&at)).await;
}

// The second begins once the first is part way through sending, after it has taken the email and
// before it has taken it out of the queue, which is when two senders could both take it.
#[when(expr = "what is queued is sent by two senders at once")]
async fn two_senders(world: &mut Accounts) {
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

#[given(expr = "sending the email has been tried {int} times, each as soon as it was due")]
#[when(expr = "sending the email has been tried {int} times, each as soon as it was due")]
async fn tried_times(world: &mut Accounts, times: usize) {
    for tried in 0..times {
        let email = world.the_email().await;
        assert!(!email.given_up, "It was given up after {tried} tries.");
        world.send_at(email.due_at).await;
    }
}

#[when(expr = "what is queued is listed")]
async fn what_is_listed(world: &mut Accounts) {
    world.listed = world.emails().await;
}

#[then(expr = "the emails are listed in the order they were queued")]
fn listed_in_order(world: &mut Accounts) {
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

#[then(expr = "the emails were sent in the order they were queued")]
fn sent_in_order(world: &mut Accounts) {
    assert_eq!(world.sent().len(), world.queued_in_order.len());
    let numbers: Vec<String> = world
        .asked()
        .iter()
        .map(|email| email.fill.get("number").cloned().unwrap_or_default())
        .collect();
    assert_eq!(numbers, world.queued_in_order);
}

#[then(expr = "the email {string} is queued for {string}")]
async fn the_email_is_queued(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is not queued: {emails:?}"
    );
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent.
#[then(expr = "nothing is queued to be sent")]
async fn nothing_is_queued(world: &mut Accounts) {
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

#[then(expr = "the queue holds {int} email(s)")]
async fn the_queue_holds(world: &mut Accounts, count: usize) {
    assert_eq!(world.emails().await.len(), count);
}

#[then(expr = "{string} was sent the email {string}")]
fn was_sent_the_email(world: &mut Accounts, to: String, kind: String) {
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

#[then(expr = "{string} was sent {int} email(s)")]
fn was_sent_count(world: &mut Accounts, to: String, count: usize) {
    assert_eq!(
        world.sent().iter().filter(|email| email.to == to).count(),
        count
    );
}

#[then(expr = "no row of the queue contains {string}")]
async fn no_queue_row_contains(world: &mut Accounts, words: String) {
    let rows = world
        .rows("select row_to_json(email_queue)::text from email_queue")
        .await;
    assert!(!rows.is_empty(), "The queue holds nothing to look in.");
    for row in rows {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

#[then(expr = "the email sent to {string} has replies going to {string}")]
fn replies_going_to(world: &mut Accounts, to: String, reply_to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to.as_deref(), Some(reply_to.as_str()));
}

#[then(expr = "the email sent to {string} has no reply address")]
fn no_reply_address(world: &mut Accounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to, None);
}

#[then(expr = "the email sent to {string} has the subject the writer wrote")]
fn the_subject(world: &mut Accounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    let asked = world.asked().into_iter().next().expect("asked");
    assert_eq!(sent.subject, format!("The subject of {}", asked.kind));
}

#[then(expr = "the email sent to {string} has the body the writer wrote")]
fn the_body(world: &mut Accounts, to: String) {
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

#[then(expr = "the writer was asked to write {string}")]
fn asked_to_write(world: &mut Accounts, kind: String) {
    assert!(world.asked().iter().any(|email| email.kind == kind));
}

#[then(expr = "the writer was asked to write it in {string}")]
fn asked_in(world: &mut Accounts, language: String) {
    assert!(world.asked().iter().any(|email| email.language == language));
}

#[then(expr = "the writer was given the link {string}")]
fn given_the_link(world: &mut Accounts, link: String) {
    assert!(
        world
            .asked()
            .iter()
            .any(|email| email.fill.get("link") == Some(&link))
    );
}

#[then(expr = "sending the email has been tried {int} time(s)")]
async fn tried(world: &mut Accounts, times: i32) {
    assert_eq!(world.the_email().await.tries, times);
}

#[then(expr = "sending the email to {string} has been tried {int} time(s)")]
async fn tried_to(world: &mut Accounts, to: String, times: i32) {
    let email = world.the_email().await;
    assert_eq!(email.to.as_deref(), Some(to.as_str()));
    assert_eq!(email.tries, times);
}

#[then(expr = "the email is due again {int} minute(s) after it last failed")]
async fn due_again(world: &mut Accounts, minutes: i64) {
    let email = world.the_email().await;
    let last = email.last_tried_at.expect("It has not been tried.");
    assert_eq!(
        email.due_at.to_millis() - last.to_millis(),
        minutes * 60_000
    );
}

#[then(expr = "the email {string} for {string} is given up")]
async fn given_up(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    let given_up = emails
        .iter()
        .filter(|email| {
            email.given_up && email.kind == kind && email.to.as_deref() == Some(to.as_str())
        })
        .count();
    assert_eq!(given_up, 1, "{kind} for {to} is not given up: {emails:?}");
}

// What the scenarios added in the Rust port ask -----------------------------------

// Each appends the account's registering, as the first event of its stream, in a request of its
// own, both underway at once.
#[when(expr = "two appends each register the same account at once")]
async fn two_appends_register_at_once(world: &mut Accounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::from("someone@example.com").expect("an email address");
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

#[then(expr = "one of them is refused with {string}")]
fn one_is_refused_with(world: &mut Accounts, code: String) {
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

#[then(expr = "the other is kept")]
fn the_other_is_kept(world: &mut Accounts) {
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

#[when(expr = "the account is forgotten expecting its stream to have been added to")]
async fn forgotten_expecting_more(world: &mut Accounts) {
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

#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert_eq!(world.events_of(&id).await, world.noted);
}

#[then(expr = "the account's key is not marked as forgotten")]
async fn key_not_forgotten(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database.as_ref().expect("There is no database.");
    let forgotten: bool =
        sqlx::query_scalar("select forgotten from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_one(&mut database.connect().await)
            .await
            .expect("the key");
    assert!(!forgotten, "The account's key is marked as forgotten.");
}

// Recorded and held, so that what is recorded next is kept in the same append.
impl Accounts {
    async fn holding(&mut self) -> Account {
        match self.holding.take() {
            Some(account) => account,
            None => self.the_account().await,
        }
    }
}

#[given(expr = "the account's name is changed to {string}, not yet kept")]
async fn renamed_not_kept(world: &mut Accounts, name: String) {
    let mut account = world.holding().await;
    let name = PersonName::from(&name).expect("a name");
    account.change_name(&name, world.moment()).expect("renamed");
    world.holding = Some(account);
}

#[given(expr = "the account is forgotten, not yet kept")]
async fn forgotten_not_kept(world: &mut Accounts) {
    let mut account = world.holding().await;
    account.forget(world.moment());
    world.holding = Some(account);
}

#[when(expr = "what the account recorded is kept")]
async fn what_was_recorded_is_kept(world: &mut Accounts) {
    let account = world
        .holding
        .take()
        .expect("The account has recorded nothing to keep.");
    world.keep(account, None).await;
}

#[given(expr = "the account's key is deleted")]
async fn the_key_is_deleted(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query("delete from account_keys where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

// Marked forgotten where nothing else is done, as no forgetting the site does leaves it: what is
// asked is what sending does with an email whose account can no longer be written to.
#[given(expr = "the account's key is marked as forgotten, its emails left in the queue")]
async fn key_marked_forgotten(world: &mut Accounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query("update account_keys set forgotten = true where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("marked");
}

#[given(expr = "the address {string} is reserved for a new account")]
async fn reserved_for_a_new_account(world: &mut Accounts, address: String) {
    world.ensure().await;
    let id = AccountId::mint();
    let by_address = world.by_address();
    let reserved = EmailAddress::from(&address).expect("an email address");
    world
        .request(|| async { by_address.reserve(&reserved, &id).await })
        .await
        .expect("reserved");
    world.reserved = Some(id);
}

#[given(expr = "that account is brought over from the old site at {string}")]
async fn that_account_brought_over(world: &mut Accounts, address: String) {
    let id = world.reserved.clone().expect("No address was reserved.");
    let account = Account::bring_over(
        id,
        &PersonName::from("Sam Someone").expect("a name"),
        &EmailAddress::from(&address).expect("an email address"),
        &world.hash(&address),
        "the old site's hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

// What the account's change of name says, read back with its key: what was kept, and not what was
// asked for, since the two differ only where the change was kept as forgotten.
#[then(expr = "the change of name reads back as {string}")]
async fn the_change_of_name_reads_back_as(world: &mut Accounts, name: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.get_events(id.value()).await })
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
#[given(expr = "a key was made for the account {string}")]
async fn a_key_left_behind(world: &mut Accounts, id: String) {
    world.ensure().await;
    let id = AccountId::read(&id).expect("an account's id");
    let keys = Arc::clone(&world.keeping().keys);
    world
        .request(|| async { keys.make_for(id.value()).await })
        .await
        .expect("made");
    let kept = world.kept_key_of(&id).await.expect("the key made");
    world.key_made_before = Some((id, kept));
}

#[then(expr = "the account's key is the one made before")]
async fn the_key_made_before(world: &mut Accounts) {
    let (id, before) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert_eq!(world.kept_key_of(&id).await, Some(before));
}

#[then(expr = "nothing is kept of the account's events")]
async fn nothing_kept_of_its_events(world: &mut Accounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

#[given(expr = "nothing is kept of the account")]
async fn nothing_kept_of_the_account(world: &mut Accounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made for an account.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

#[then(expr = "sending is refused with {string}")]
fn sending_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "Sending was not refused with it."
    );
}
