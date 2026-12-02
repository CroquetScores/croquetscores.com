// The steps of registering an account, over the world of what keeps accounts: the application's
// mediator, validating each registration and running it in a transaction, with registering's
// handler over the accounts, the accounts found by their address, the email queue, the record of
// emails written, the requests already handled and the site's signed links. Included by the steps
// of registering.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use async_trait::async_trait;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::links::Links;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::moments::shifted_by;
use croquetscores_application::operations::accounts::register_account::{
    RegisterAccount, RegisterAccountHandler, RegisterAccountValidator, RegisteringWith,
};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::validation_behaviour::{ValidationBehaviour, broken_by};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::signed_links::SignedLinks;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Opaque, Store, a_key, code_of};

// The store the accounts are kept in, which fails every append once the scenario says recording the
// account will, so that what is kept with the account can be seen to go with it.
struct Refusing {
    store: Arc<ProjectingEventStore<Store>>,
    refusing: Arc<std::sync::atomic::AtomicBool>,
}

#[async_trait]
impl EventStore for Refusing {
    type Event = Event;

    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        if self.refusing.load(Ordering::Relaxed) {
            return Err("Recording the account failed.".into());
        }
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    async fn get_events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        self.store.get_events(stream).await
    }
}

impl Accounts {
    pub fn mediator(&self) -> &Mediator {
        self.mediator
            .as_ref()
            .expect("The application's registering has not been stood up.")
    }

    // The site's links, made the first time anything asks, so that what registering makes and
    // what confirming reads are signed with the one key.
    pub fn links(&mut self) -> Arc<dyn Links> {
        Arc::clone(
            &self
                .links
                .get_or_insert_with(|| Opaque(Arc::new(SignedLinks::new(&a_key()))))
                .0,
        )
    }

    fn emails_written(&self) -> PostgresEmailsWritten {
        PostgresEmailsWritten::new(self.unit_of_work())
    }

    // Sends the registration at `which`, keeping how it was answered.
    pub async fn send(&mut self, which: usize) {
        self.send_from(which, "croquetscores.com").await;
    }

    async fn send_from(&mut self, which: usize, website: &str) {
        let (request_id, address) = self.registrations[which].clone();
        let command =
            RegisterAccount::new(&request_id, &address, "en", website, Some(self.moment()))
                .expect("a registration");
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }

    pub fn settle(&mut self, outcome: Result<(), Failure>) {
        match outcome {
            Ok(()) => {
                self.failure = None;
                self.outcomes.push(None);
            }
            Err(failure) => {
                if let Some(broken) = broken_by(&failure) {
                    self.broken = broken.to_vec();
                    self.rules_checked = 0;
                }
                let code = code_of(&failure);
                self.failure = Some(code.clone());
                self.outcomes.push(Some(code));
            }
        }
    }

    pub fn write(&mut self, address: &str) {
        self.registrations.push((a_key(), address.to_owned()));
    }

    // The account registered at `address`, in any case, read back.
    pub async fn account_at(&self, address: &str) -> Option<Account> {
        let by_address = self.by_address();
        let address = EmailAddress::from(address).expect("an email address");
        let id = self
            .request(|| async { by_address.find(&address).await })
            .await
            .expect("looked")?;
        Some(self.read_back(&id).await.expect("read back"))
    }

    async fn queued_for(
        &self,
        address: &str,
    ) -> Vec<croquetscores_infrastructure::postgres_email_queue::QueuedEmail> {
        self.emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect()
    }

    async fn the_email_queued_for(
        &self,
        address: &str,
    ) -> croquetscores_infrastructure::postgres_email_queue::QueuedEmail {
        let queued = self.queued_for(address).await;
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("one email")
    }

    fn two_outcomes(&self) -> (Option<String>, Option<String>) {
        assert_eq!(
            self.outcomes.len(),
            2,
            "{} answers came back.",
            self.outcomes.len()
        );
        (self.outcomes[0].clone(), self.outcomes[1].clone())
    }
}

// Standing it up ------------------------------------------------------------------------

#[given(expr = "the application's registering")]
pub async fn the_applications_registering(world: &mut Accounts) {
    world.ensure().await;
    let unit_of_work = world.unit_of_work();
    let store = Refusing {
        store: Arc::clone(&world.keeping().projecting),
        refusing: Arc::clone(&world.refusing),
    };
    let accounts = Arc::new(AggregateRepository::new(
        store,
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ));
    let handler = RegisterAccountHandler::new(RegisteringWith {
        accounts,
        by_address: world.by_address(),
        addresses: Arc::clone(world.hasher.as_ref().expect("a hasher"))
            as Arc<dyn EmailAddressHasher>,
        queue: Arc::clone(&world.keeping().queue) as _,
        written: Arc::new(world.emails_written()),
        handled: Arc::new(PostgresHandledRequests::new(Arc::clone(&unit_of_work))),
        links: world.links(),
    });
    let validation = ValidationBehaviour::default();
    validation
        .register_command(RegisterAccountValidator)
        .expect("registered");
    world.validation = Some(validation.clone());
    let mut mediator = Mediator::default();
    // Validated first, so that a registration breaking a rule is refused before a transaction is
    // opened for it.
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(unit_of_work));
    mediator.handle_command(handler).expect("registered");
    world.mediator = Some(mediator);
}

// What is there already -----------------------------------------------------------------

async fn has_an_account(world: &mut Accounts, address: &str, confirmed: bool) {
    world.register(address, AccountId::mint()).await;
    if confirmed {
        let name = PersonName::from("Sam Someone").expect("a name");
        world
            .change(|account, at| {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed")
            })
            .await;
    }
}

#[given(expr = "{string} has an account, confirmed")]
async fn has_an_account_confirmed(world: &mut Accounts, address: String) {
    has_an_account(world, &address, true).await;
}

#[given(expr = "{string} has an account, not confirmed")]
async fn has_an_account_not_confirmed(world: &mut Accounts, address: String) {
    has_an_account(world, &address, false).await;
}

// Written a few minutes ago, so that they are inside the hour whatever the scenario's moment is.
async fn written_to(world: &mut Accounts, address: &str, kind: &str, times: usize) {
    let id = world
        .account_at(address)
        .await
        .expect("an account")
        .id()
        .clone();
    let at = shifted_by(world.moment(), -5 * 60 * 1000);
    let written = world.emails_written();
    for _ in 0..times {
        world
            .request(|| async {
                written
                    .record(&WrittenTo::Account(id.clone()), kind, at)
                    .await
            })
            .await
            .expect("recorded");
    }
}

#[given(expr = "{string} has been registered {int} times in the last hour")]
async fn registered_times(world: &mut Accounts, address: String, times: usize) {
    written_to(world, &address, "Email.AlreadyRegistered", times).await;
}

#[given(expr = "the link has been sent again to {string} {int} times in the last hour")]
async fn sent_again_times(world: &mut Accounts, address: String, times: usize) {
    written_to(world, &address, "Email.ConfirmAddressAgain", times).await;
}

#[given(expr = "recording the account will fail")]
fn recording_will_fail(world: &mut Accounts) {
    world.refusing.store(true, Ordering::Relaxed);
}

#[given(expr = "an hour and a minute have passed")]
fn an_hour_and_a_minute(world: &mut Accounts) {
    world.now = Some(shifted_by(world.moment(), 61 * 60 * 1000));
}

// Making and sending ----------------------------------------------------------------------

#[when(expr = "a registration is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = RegisterAccount::new(
        "",
        "someone@example.com",
        "en",
        "croquetscores.com",
        Some(world.moment()),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

#[then(expr = "making it is refused with {string}")]
fn making_it_is_refused(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}

#[given(expr = "a registration for {string}")]
#[given(expr = "another registration for {string}")]
fn a_registration_for(world: &mut Accounts, address: String) {
    world.write(&address);
}

#[when(expr = "it is sent")]
#[when(expr = "it is sent again with the same request id")]
async fn it_is_sent(world: &mut Accounts) {
    world.send(0).await;
}

#[when(expr = "a registration for {string} is sent")]
async fn a_registration_is_sent(world: &mut Accounts, address: String) {
    world.write(&address);
    world.send(world.registrations.len() - 1).await;
}

// Each in a request of its own, all underway at once.
async fn sent_at_once(world: &mut Accounts, which: std::ops::Range<usize>) {
    let at = world.moment();
    let commands: Vec<RegisterAccount> = world.registrations[which]
        .iter()
        .map(|(request_id, address)| {
            RegisterAccount::new(request_id, address, "en", "croquetscores.com", Some(at))
                .expect("a registration")
        })
        .collect();
    let mediator = world.mediator();
    let outcomes =
        futures::future::join_all(commands.into_iter().map(|command| mediator.send(command))).await;
    for outcome in outcomes {
        world.settle(outcome);
    }
}

#[when(expr = "the two are sent at once")]
async fn the_two_at_once(world: &mut Accounts) {
    sent_at_once(world, 0..2).await;
}

#[when(expr = "{int} registrations for {string} are sent at once")]
async fn many_at_once(world: &mut Accounts, count: usize, address: String) {
    let first = world.registrations.len();
    for _ in 0..count {
        world.write(&address);
    }
    sent_at_once(world, first..first + count).await;
}

// What came of it ---------------------------------------------------------------------------

#[then(expr = "the first rule broken is {string}")]
fn the_first_rule(world: &mut Accounts, code: String) {
    assert_eq!(
        world.broken.first().map(|rule| rule.code),
        Some(code.as_str())
    );
    world.rules_checked = 1;
}

#[then(expr = "no other rule is broken")]
fn no_other_rule(world: &mut Accounts) {
    assert_eq!(world.broken.len(), world.rules_checked);
}

#[then(expr = "there is an account for {string}")]
async fn there_is_an_account(world: &mut Accounts, address: String) {
    assert!(
        world.account_at(&address).await.is_some(),
        "There is no account for {address}."
    );
}

#[then(expr = "there is no account for {string}")]
async fn there_is_no_account(world: &mut Accounts, address: String) {
    assert!(
        world.account_at(&address).await.is_none(),
        "There is an account for {address}."
    );
}

#[then(expr = "there is one account for {string}")]
async fn there_is_one_account(world: &mut Accounts, address: String) {
    let hash = world
        .hasher
        .as_ref()
        .expect("a hasher")
        .hash(&EmailAddress::from(&address).expect("an email address"));
    let database = world.database.as_ref().expect("There is no database.");
    let accounts: i64 = sqlx::query_scalar(
        "select count(*) from accounts_by_email_address where email_address_hash = $1",
    )
    .bind(hash)
    .fetch_one(&mut database.connect().await)
    .await
    .expect("counted");
    assert_eq!(accounts, 1);
}

#[then(expr = "the account for {string} is not confirmed")]
async fn not_confirmed(world: &mut Accounts, address: String) {
    assert!(
        !world
            .account_at(&address)
            .await
            .expect("an account")
            .confirmed()
    );
}

#[then(expr = "the account for {string} has no name")]
async fn has_no_name(world: &mut Accounts, address: String) {
    assert!(
        world
            .account_at(&address)
            .await
            .expect("an account")
            .name()
            .is_none()
    );
}

#[then(expr = "the account for {string} has no password")]
async fn has_no_password(world: &mut Accounts, address: String) {
    assert!(
        world
            .account_at(&address)
            .await
            .expect("an account")
            .password_hash()
            .is_none()
    );
}

#[then(expr = "the account for {string} has recorded {int} event(s)")]
async fn has_recorded(world: &mut Accounts, address: String, count: u64) {
    let account = world.account_at(&address).await.expect("an account");
    assert_eq!(account.expected_version(), count);
}

#[then(expr = "the email queued for {string} carries a link")]
async fn carries_a_link(world: &mut Accounts, address: String) {
    assert!(
        world.the_email_queued_for(&address).await.link.is_some(),
        "It carries no link."
    );
}

#[then(expr = "the email queued for {string} is filled with no link")]
async fn filled_with_no_link(world: &mut Accounts, address: String) {
    assert_eq!(world.the_email_queued_for(&address).await.link, None);
}

#[then(expr = "the email queued for {string} never stops working")]
async fn never_stops(world: &mut Accounts, address: String) {
    assert_eq!(
        world.the_email_queued_for(&address).await.link_works_until,
        None
    );
}

#[then(expr = "the email queued for {string} stops working at {string}")]
async fn stops_working_at(world: &mut Accounts, address: String, at: String) {
    let until = world.the_email_queued_for(&address).await.link_works_until;
    assert_eq!(until, Some(crate::accounts::moment(&at)));
}

#[then(expr = "{int} emails are queued for {string}")]
async fn emails_are_queued_for(world: &mut Accounts, count: usize, address: String) {
    assert_eq!(world.queued_for(&address).await.len(), count);
}

#[then(expr = "one email is queued for {string}")]
async fn one_email_is_queued_for(world: &mut Accounts, address: String) {
    assert_eq!(world.queued_for(&address).await.len(), 1);
}

#[then(expr = "nothing is queued for {string}")]
#[then(expr = "nothing more is queued for {string}")]
async fn nothing_is_queued_for(world: &mut Accounts, address: String) {
    let queued = world.queued_for(&address).await;
    assert!(
        queued.is_empty(),
        "Something is queued for {address}: {queued:?}"
    );
}

#[then(expr = "nothing more is queued to be sent, to any address")]
async fn nothing_more_to_any(world: &mut Accounts) {
    let queued = world.emails().await;
    assert!(queued.is_empty(), "Something is queued: {queued:?}");
}

#[then(expr = "the two answers are the same")]
fn the_two_answers_are_the_same(world: &mut Accounts) {
    let (first, second) = world.two_outcomes();
    assert_eq!(first, second);
}

#[then(expr = "neither of them was refused")]
fn neither_was_refused(world: &mut Accounts) {
    let (first, second) = world.two_outcomes();
    assert_eq!((first, second), (None, None));
}

#[then(expr = "none of them was refused")]
fn none_was_refused(world: &mut Accounts) {
    assert!(
        world.outcomes.iter().all(Option::is_none),
        "One was refused: {:?}",
        world.outcomes
    );
}

#[then(expr = "neither answer names {string}")]
fn neither_names(world: &mut Accounts, code: String) {
    let (first, second) = world.two_outcomes();
    for outcome in [first, second].into_iter().flatten() {
        assert!(!outcome.contains(&code), "An answer names {code}.");
    }
}

#[when(expr = "a registration for {string} from {string} is sent")]
async fn a_registration_from_is_sent(world: &mut Accounts, address: String, website: String) {
    world.write(&address);
    world
        .send_from(world.registrations.len() - 1, &website)
        .await;
}
