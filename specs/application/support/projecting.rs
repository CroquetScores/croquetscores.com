//! The world and the steps of the projecting store's feature. What stands behind "an event store
//! with projections", the store the projecting store stands in front of, and where a projection
//! keeps its notes, are for the infrastructure's steps to say
//! (`specs/infrastructure/support/postgres/postgres_projecting.rs`), since the feature is written
//! for any store and these steps may name none. Included by the steps of the feature.
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::{AccountId, AccountKind};
use croquetscores_domain::id::Id;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

/// An event that means nothing, which is the point: it is called something so that a scenario can
/// tell which came back where. Every example event is caused by one account at one moment, since
/// nothing here reads a clock, any more than the application does.
#[derive(Debug, Clone)]
pub struct ExampleEvent {
    pub called: String,
}

/// The account that causes every example event.
pub const CAUSED_BY: &str = "account/123e4567-e89b-42d3-a456-426614174000";
/// The moment every example event happens at.
pub const HAPPENED_AT: &str = "2026-09-17T09:00:00.000Z";

/// The store the projecting store stands in front of.
pub type Underlying = Arc<dyn EventStore<Event = ExampleEvent>>;

type Store = ProjectingEventStore<Underlying>;

/// Where a projection keeps notes, as part of whatever the append it is given is part of: so a note
/// is kept when the append is, and not when it is not.
#[async_trait]
pub trait Notes: Send + Sync {
    /// A projection that writes `note`, whatever it is given.
    fn writes(&self, note: &str) -> Box<dyn Projection<ExampleEvent>>;

    /// The notes kept, as anybody looking afterwards would find them, in order.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the notes cannot be reached or does not answer,
    /// as the notes table does where the scenario's database cannot be.
    async fn kept(&self) -> Vec<String>;
}

/// Everything one example projection was given by one append.
#[derive(Debug, Clone)]
struct Delivery {
    stream: String,
    first_event: u64,
    called: Vec<String>,
}

/// An example projection, which keeps what it is given.
struct Recording(Arc<Mutex<Vec<Delivery>>>);

#[async_trait]
impl Projection<ExampleEvent> for Recording {
    /// Keeps what it was given, beside what it was given before.
    ///
    /// # Panics
    ///
    /// Where the lock on what it was given is poisoned, by a step that panicked holding it.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[ExampleEvent],
    ) -> Result<(), Failure> {
        self.0.lock().expect("the deliveries").push(Delivery {
            stream: stream.to_owned(),
            first_event,
            called: events.iter().map(|event| event.called.clone()).collect(),
        });
        Ok(())
    }
}

/// The failure a projection, or whatever appends, is made to give, which a scenario recognises as
/// its own.
#[derive(Debug)]
struct PlantedFailure(String);

impl fmt::Display for PlantedFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PlantedFailure {}

/// An example projection that fails, and keeps the failure it gave for the scenario to recognise.
struct Failing(Arc<Mutex<Option<String>>>);

#[async_trait]
impl Projection<ExampleEvent> for Failing {
    /// Fails with a planted failure, kept for the scenario to recognise.
    ///
    /// # Panics
    ///
    /// Where the lock on the planted failure is poisoned, by a step that panicked holding it.
    async fn project(
        &self,
        _stream: &str,
        _first_event: u64,
        _events: &[ExampleEvent],
    ) -> Result<(), Failure> {
        let failure = PlantedFailure("The projection failed.".to_owned());
        *self.0.lock().expect("the planted failure") = Some(failure.0.clone());
        Err(Box::new(failure))
    }
}

type Projections = Vec<Box<dyn Projection<ExampleEvent>>>;

/// The world of the projecting store's feature.
#[derive(Debug, Default, World)]
pub struct Appending {
    /// The store the projecting store stands in front of, and where the transaction an append is
    /// made in is begun, as a request's would be.
    pub underlying: Option<Opaque<Underlying>>,
    /// Where the transaction an append is made in is begun.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    /// Where a projection keeps its notes.
    pub notes: Option<Opaque<Arc<dyn Notes>>>,
    /// What the infrastructure stood up behind the world.
    pub behind: Behind,
    /// Kept until the first append, which is when the store is made with them: projections are
    /// given to a store when it is made, and a scenario names them after it has asked for one.
    projections: Opaque<Projections>,
    store: Option<Opaque<Store>>,
    /// What each example projection was given, by what the scenario calls it, and how many of it
    /// the scenario has named.
    deliveries: HashMap<String, Arc<Mutex<Vec<Delivery>>>>,
    named: HashMap<String, usize>,
    pending_events: Vec<ExampleEvent>,
    streams: Vec<Id<AccountKind>>,
    planted: Arc<Mutex<Option<String>>>,
    fails_once: bool,
    failure: Option<Failure>,
}

impl Appending {
    /// Where the transaction an append is made in is begun.
    ///
    /// # Panics
    ///
    /// Where no event store has been stood up.
    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no event store.")
                .0,
        )
    }

    /// Where a projection keeps its notes.
    ///
    /// # Panics
    ///
    /// Where no place to keep notes has been stood up.
    fn notes(&self) -> Arc<dyn Notes> {
        Arc::clone(&self.notes.as_ref().expect("There is no place for notes.").0)
    }
    /// The stream the scenario named first.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no stream.
    fn stream(&self) -> String {
        self.streams
            .first()
            .expect("No stream was named.")
            .value()
            .to_owned()
    }

    fn example_projection(&mut self, called: &str) {
        let given = Arc::new(Mutex::new(Vec::new()));
        self.deliveries
            .insert(called.to_owned(), Arc::clone(&given));
        self.projections.0.push(Box::new(Recording(given)));
    }

    /// Everything the example projection `called` was given, one append to each.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no example projection `called`, or the lock on what it was
    /// given is poisoned.
    fn given_to(&self, called: &str) -> Vec<Delivery> {
        self.deliveries
            .get(called)
            .unwrap_or_else(|| panic!("There is no {called}."))
            .lock()
            .expect("the deliveries")
            .clone()
    }

    /// Every event given to it, across every append, in the order it was given.
    ///
    /// # Panics
    ///
    /// As `given_to` does: where the scenario has named no example projection `called`, or the
    /// lock on what it was given is poisoned.
    fn events_given_to(&self, called: &str) -> Vec<String> {
        self.given_to(called)
            .into_iter()
            .flat_map(|delivery| delivery.called)
            .collect()
    }

    /// What the example projection was given by the last append.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no example projection, it was given nothing, or the lock on
    /// what it was given is poisoned.
    fn last_given(&self) -> Delivery {
        self.given_to("projection")
            .pop()
            .expect("The projection was given nothing.")
    }

    /// The projecting store, made the first time it is asked for with the projections named so
    /// far.
    ///
    /// # Panics
    ///
    /// Where no event store has been stood up.
    fn store(&mut self) -> &Store {
        if self.store.is_none() {
            let projections = std::mem::take(&mut self.projections.0);
            let store = Arc::clone(
                &self
                    .underlying
                    .as_ref()
                    .expect("There is no event store.")
                    .0,
            );
            self.store = Some(Opaque(ProjectingEventStore::new(store, projections)));
        }
        &self.store.as_ref().expect("a store").0
    }

    fn named(&mut self, called: &str, position: usize) {
        let named = self.named.entry(called.to_owned()).or_insert(0);
        *named = (*named).max(position + 1);
    }
}

/// Where in the events a projection was given "first" and "second" are.
///
/// # Panics
///
/// Where `which` is neither "first" nor "second".
fn position_of(which: &str) -> usize {
    match which {
        "first" => 0,
        "second" => 1,
        other => panic!("There is no {other} event."),
    }
}

#[given(expr = "a stream nobody has written to")]
fn a_stream(world: &mut Appending) {
    world.streams.push(AccountId::mint());
}

// The projections ----------------------------------------------------------

#[given(expr = "an example projection")]
fn an_example_projection(world: &mut Appending) {
    world.example_projection("projection");
}

#[given(expr = "another example projection")]
fn another_example_projection(world: &mut Appending) {
    world.example_projection("other projection");
}

#[given(expr = "a projection that fails")]
fn a_projection_that_fails(world: &mut Appending) {
    let planted = Arc::clone(&world.planted);
    world.projections.0.push(Box::new(Failing(planted)));
}

/// Names a projection that writes `note` where notes are kept.
///
/// # Panics
///
/// Where no place to keep notes has been stood up.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a projection that writes the note {string}")]
fn a_projection_that_writes(world: &mut Appending, note: String) {
    let writes = world.notes().writes(&note);
    world.projections.0.push(writes);
}

/// The next request fails once its work is done: after the events have been appended and projected,
/// and before anything is committed. Once, so that looking afterwards at what was kept is not
/// refused the same way.
#[given(expr = "whatever appends the events fails once they are appended")]
fn whatever_appends_fails(world: &mut Appending) {
    world.fails_once = true;
}

#[given(expr = "an event called {string}")]
fn an_event_called(world: &mut Appending, called: String) {
    world.pending_events.push(ExampleEvent { called });
}

// Appending ----------------------------------------------------------------

/// Appends the events named so far to the stream, in a transaction of their own, keeping what it
/// failed with for the steps that ask.
///
/// # Panics
///
/// Where the scenario has named no stream, no event store has been stood up, or a projection
/// panics, as an example projection does where the lock on what it keeps is poisoned.
#[given(expr = "the events are appended expecting version {int}")]
#[when(expr = "the events are appended expecting version {int}")]
async fn the_events_are_appended(world: &mut Appending, expected_version: u64) {
    let events = std::mem::take(&mut world.pending_events);
    let stream = world.stream();
    let fails = std::mem::take(&mut world.fails_once);
    let transactions = world.transactions();
    let store = world.store();
    let outcome = transactions
        .in_transaction(Box::pin(async {
            store
                .append_events(&stream, expected_version, &events)
                .await?;
            if fails {
                return Err(Box::new(PlantedFailure(
                    "What appended the events failed afterwards.".to_owned(),
                )) as Failure);
            }
            Ok(())
        }))
        .await;
    world.failure = outcome.err();
}

// What they were given -----------------------------------------------------

/// Checks the event the projection was given at `which` place.
///
/// # Panics
///
/// Where it was given another event, or none there; where `which` is neither "first" nor
/// "second"; or where the scenario named no example projection.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} event the projection was given is {string}")]
fn event_given_to_the_projection(world: &mut Appending, which: String, event: String) {
    let position = position_of(&which);
    assert_eq!(
        world.events_given_to("projection").get(position),
        Some(&event)
    );
    world.named("projection", position);
}

/// Checks the event the other projection was given at `which` place.
///
/// # Panics
///
/// Where it was given another event, or none there; where `which` is neither "first" nor
/// "second"; or where the scenario named no other example projection.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} event the other projection was given is {string}")]
fn event_given_to_the_other_projection(world: &mut Appending, which: String, event: String) {
    let position = position_of(&which);
    assert_eq!(
        world.events_given_to("other projection").get(position),
        Some(&event)
    );
    world.named("other projection", position);
}

/// Checks the projection was given no event beyond those the scenario has named.
///
/// # Panics
///
/// Where it was given more or fewer, or the scenario named no example projection.
#[then(expr = "the projection was given no other event")]
fn the_projection_was_given_no_other_event(world: &mut Appending) {
    let given = world.events_given_to("projection");
    assert_eq!(
        given.len(),
        world.named.get("projection").copied().unwrap_or(0),
        "It was given {given:?}."
    );
}

/// Checks the projection was given nothing at all.
///
/// # Panics
///
/// Where it was given something, or the scenario named no example projection.
#[then(expr = "the projection was given nothing")]
fn the_projection_was_given_nothing(world: &mut Appending) {
    assert!(world.given_to("projection").is_empty());
}

/// Checks the projection was told the stream the events were appended to.
///
/// # Panics
///
/// Where it was told another stream, was given nothing, or the scenario named no stream or no
/// example projection.
#[then(expr = "the projection was told the stream")]
fn the_projection_was_told_the_stream(world: &mut Appending) {
    assert_eq!(world.last_given().stream, world.stream());
}

/// Checks the projection was told where in the stream the events it was last given begin.
///
/// # Panics
///
/// Where it was told another place, was given nothing, or the scenario named no example
/// projection.
#[then(expr = "the projection was told they begin at event {int} of the stream")]
fn the_projection_was_told_they_begin(world: &mut Appending, first: u64) {
    assert_eq!(world.last_given().first_event, first);
}

// What was kept, and what failed -------------------------------------------

// "There" means committed, and so there for anybody who looks.
/// The notes kept.
///
/// # Panics
///
/// Where no place to keep notes has been stood up, or it cannot be reached or does not answer.
async fn notes(world: &Appending) -> Vec<String> {
    world.notes().kept().await
}

/// Checks `note` is among the notes kept.
///
/// # Panics
///
/// Where it is not, or the notes cannot be read.
#[then(expr = "the note {string} is there")]
async fn the_note_is_there(world: &mut Appending, note: String) {
    let notes = notes(world).await;
    assert!(notes.contains(&note), "The notes are {notes:?}.");
}

/// Checks no notes are kept.
///
/// # Panics
///
/// Where any are, or the notes cannot be read.
#[then(expr = "no notes are there")]
async fn no_notes_are_there(world: &mut Appending) {
    assert_eq!(notes(world).await, Vec::<String>::new());
}

/// Checks the stream holds no events, read in a transaction of its own.
///
/// # Panics
///
/// Where it holds some, the scenario has named no stream, no event store has been stood up, or
/// the store fails to read the stream.
#[then(expr = "the stream holds no events")]
async fn the_stream_holds_no_events(world: &mut Appending) {
    let stream = world.stream();
    let transactions = world.transactions();
    let store = world.store();
    let mut events = Vec::new();
    transactions
        .in_transaction(Box::pin(async {
            events = store.events(&stream).await?;
            Ok(())
        }))
        .await
        .expect("read");
    assert!(events.is_empty(), "The stream holds {events:?}.");
}

/// Checks the last append failed with the failure the failing projection planted.
///
/// # Panics
///
/// Where no projection failed, the append did not fail, or it failed with something other than
/// the projection's own failure; or where the lock on the planted failure is poisoned.
#[then(expr = "appending fails with the projection's own failure")]
fn appending_fails_with_the_projections_failure(world: &mut Appending) {
    let planted = world
        .planted
        .lock()
        .expect("the planted failure")
        .clone()
        .expect("No projection failed.");
    let failure = world.failure.as_ref().expect("Appending did not fail.");
    let own = failure
        .downcast_ref::<PlantedFailure>()
        .expect("The failure was not the projection's own.");
    assert_eq!(own.0, planted);
}

/// Checks the last append was refused with `code`.
///
/// # Panics
///
/// Where the append was accepted, or it failed with anything other than a refusal with `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "appending is refused with {string}")]
fn appending_is_refused_with(world: &mut Appending, code: String) {
    let failure = world
        .failure
        .as_ref()
        .expect("Expected a refusal, and the append was accepted.");
    let refused = failure.downcast_ref::<Refused>();
    assert_eq!(
        refused.map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}
