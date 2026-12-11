// The world and the steps of the event store's feature, which the Postgres store's is held to as
// well, adding steps of its own: so they are written in the same words, and each step is defined
// once, here. What stands behind "an event store" is for the infrastructure's steps to say
// (specs/rust/infrastructure/support/postgres_event_stores.rs), since the feature is written for any
// store and these steps may name none. Included by the steps of both features.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::accounts::account::{AccountId, AccountKind};
use croquetscores_domain::id::Id;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

// The example kinds of event. They mean nothing, which is the point: each is called something so
// that a scenario can tell which came back where, and two kinds let it tell kinds apart. Every
// example event is caused by one account at one moment, since nothing here reads a clock. Only a
// store that is told how to keep each kind tells them apart, which the Postgres store's scenarios
// are about.
#[derive(Debug, Clone, PartialEq)]
pub enum ExampleEvent {
    Example {
        called: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
    Other {
        called: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
}

const CAUSED_BY: &str = "account/123e4567-e89b-42d3-a456-426614174000";
const HAPPENED_AT: &str = "2026-09-17T09:00:00.000Z";

pub fn caused_by() -> AccountId {
    AccountId::from_str(CAUSED_BY).expect("an account")
}

pub fn happened_at() -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(HAPPENED_AT).expect("a moment")
}

pub fn example(called: &str) -> ExampleEvent {
    ExampleEvent::Example {
        called: called.to_owned(),
        by: caused_by(),
        at: happened_at(),
    }
}

impl ExampleEvent {
    pub fn called(&self) -> &str {
        let (Self::Example { called, .. } | Self::Other { called, .. }) = self;
        called
    }

    pub fn stamp(&self) -> (&AccountId, ReadOnlyDate) {
        let (Self::Example { by, at, .. } | Self::Other { by, at, .. }) = self;
        (by, *at)
    }
}

pub type Store = Arc<dyn EventStore<Event = ExampleEvent>>;

#[derive(Debug, Default, World)]
pub struct Stores {
    pub store: Option<Opaque<Store>>,
    pub other_store: Option<Opaque<Store>>,
    // Where the transaction an append or a read is made in is begun, as a request's would be.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    pub behind: Behind,
    pub streams: Vec<Id<AccountKind>>,
    pub pending_events: Vec<ExampleEvent>,
    pub read_back: Option<Vec<ExampleEvent>>,
    read_checked: usize,
    pub failure: Option<Failure>,
}

impl Stores {
    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no event store.")
                .0,
        )
    }

    pub fn store(&self) -> Store {
        Arc::clone(&self.store.as_ref().expect("There is no event store.").0)
    }

    pub fn stream(&self, which: usize) -> String {
        self.streams
            .get(which)
            .expect("No stream was named.")
            .value()
            .to_owned()
    }

    async fn append(&mut self, stream: usize, expecting: u64) {
        let events = std::mem::take(&mut self.pending_events);
        let stream = self.stream(stream);
        let store = self.store();
        self.failure = self
            .transactions()
            .in_transaction(Box::pin(async {
                store.append_events(&stream, expecting, &events).await
            }))
            .await
            .err();
    }

    pub async fn read(&mut self, store: Store, stream: usize) {
        // Nothing is left from an earlier read, so a read that fails is never mistaken for one that
        // found nothing.
        self.read_back = None;
        let stream = self.stream(stream);
        let mut read = None;
        let outcome = self
            .transactions()
            .in_transaction(Box::pin(async {
                read = Some(store.events(&stream).await?);
                Ok(())
            }))
            .await;
        match outcome {
            Ok(()) => self.read_back = read,
            Err(failure) => self.failure = Some(failure),
        }
        self.read_checked = 0;
    }

    pub fn read_back(&self) -> &[ExampleEvent] {
        self.read_back
            .as_deref()
            .expect("Nothing has been read back.")
    }

    fn current(&self) -> &ExampleEvent {
        assert!(self.read_checked > 0, "No event has been named yet.");
        &self.read_back()[self.read_checked - 1]
    }

    pub fn code_of_failure(&self, what: &str) -> &'static str {
        let failure = self
            .failure
            .as_ref()
            .unwrap_or_else(|| panic!("Expected a refusal, and {what} was accepted."));
        failure
            .downcast_ref::<Refused>()
            .map(Refused::code)
            .unwrap_or_else(|| panic!("It failed rather than being refused: {failure:?}"))
    }
}

fn position(which: &str) -> usize {
    match which {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        other => panic!("There is no {other} event."),
    }
}

// The store and its streams --------------------------------------------

#[given(expr = "a stream nobody has written to")]
#[given(expr = "another stream nobody has written to")]
fn a_stream(world: &mut Stores) {
    world.streams.push(AccountId::mint());
}

#[given(expr = "a stream holding {int} events")]
async fn a_stream_holding(world: &mut Stores, count: usize) {
    world.streams.push(AccountId::mint());
    world.pending_events = (1..=count)
        .map(|at| example(&format!("already there {at}")))
        .collect();
    world.append(world.streams.len() - 1, 0).await;
    assert!(
        world.failure.is_none(),
        "The events already there could not be appended."
    );
}

#[given(expr = "an event called {string}")]
fn an_event_called(world: &mut Stores, called: String) {
    world.pending_events.push(example(&called));
}

// Appending and reading back ---------------------------------------------

#[given(expr = "the events are appended expecting version {int}")]
#[when(expr = "the events are appended expecting version {int}")]
async fn the_events_are_appended(world: &mut Stores, expecting: u64) {
    world.append(0, expecting).await;
}

#[when(expr = "the events are appended to the other stream expecting version {int}")]
async fn appended_to_the_other_stream(world: &mut Stores, expecting: u64) {
    world.append(1, expecting).await;
}

#[when(expr = "no events are appended expecting version {int}")]
async fn no_events_are_appended(world: &mut Stores, expecting: u64) {
    world.pending_events.clear();
    world.append(0, expecting).await;
}

#[when(expr = "the stream is read back")]
async fn the_stream_is_read_back(world: &mut Stores) {
    let store = world.store();
    world.read(store, 0).await;
}

#[when(expr = "the other stream is read back")]
async fn the_other_stream_is_read_back(world: &mut Stores) {
    let store = world.store();
    world.read(store, 1).await;
}

// A caller doing as it likes with what it was given. A store that handed back the stream itself
// would be added to by this.
#[when(expr = "what was read back is added to")]
fn what_was_read_back_is_added_to(world: &mut Stores) {
    world
        .read_back
        .as_mut()
        .expect("Nothing has been read back.")
        .push(example("never appended"));
}

// What came of it --------------------------------------------------------

#[then(expr = "it holds no events")]
fn it_holds_no_events(world: &mut Stores) {
    assert_eq!(world.read_back(), &[]);
}

#[then(expr = "the {word} event is {string}")]
fn the_event_is(world: &mut Stores, which: String, called: String) {
    let at = position(&which);
    let event = world
        .read_back()
        .get(at)
        .unwrap_or_else(|| panic!("There is no {which} event."));
    assert_eq!(event.called(), called);
    world.read_checked = world.read_checked.max(at + 1);
}

#[then(expr = "there are no more events")]
fn there_are_no_more_events(world: &mut Stores) {
    assert_eq!(
        world.read_back().len(),
        world.read_checked,
        "It holds {:?}.",
        world.read_back()
    );
}

#[then(expr = "it was caused by the account the event was created with")]
fn it_was_caused_by(world: &mut Stores) {
    assert_eq!(world.current().stamp().0, &caused_by());
}

#[then(expr = "it happened at the moment the event was created with")]
fn it_happened_at(world: &mut Stores) {
    assert_eq!(world.current().stamp().1, happened_at());
}

#[then(expr = "appending is refused with {string}")]
fn appending_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("the append"), code);
}

#[then(expr = "appending is accepted")]
fn appending_is_accepted(world: &mut Stores) {
    assert!(
        world.failure.is_none(),
        "It was refused: {:?}",
        world.failure
    );
}
