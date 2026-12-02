// The world and the steps of the projecting store's feature. What stands behind "an event store with
// projections", the store the projecting store stands in front of, and where a projection keeps its
// notes, are for the infrastructure's steps to say
// (specs/rust/infrastructure/support/postgres_projecting.rs), since the feature is written for any
// store and these steps may name none. Included by the steps of the feature.
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::projection::Projection;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::accounts::account::{AccountId, AccountKind};
use croquetscores_domain::id::Id;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

// An event that means nothing, which is the point: it is called something so that a scenario can
// tell which came back where. Every example event is caused by one account at one moment, since
// nothing here reads a clock, any more than the application does.
#[derive(Debug, Clone)]
pub struct ExampleEvent {
    pub called: String,
}

pub const CAUSED_BY: &str = "account/123e4567-e89b-42d3-a456-426614174000";
pub const HAPPENED_AT: &str = "2026-09-17T09:00:00.000Z";

pub type Underlying = Arc<dyn EventStore<Event = ExampleEvent>>;

type Store = ProjectingEventStore<Underlying>;

// Where a projection keeps notes, as part of whatever the append it is given is part of: so a note
// is kept when the append is, and not when it is not.
#[async_trait]
pub trait Notes: Send + Sync {
    // A projection that writes `note`, whatever it is given.
    fn writes(&self, note: &str) -> Box<dyn Projection<ExampleEvent>>;

    // The notes kept, as anybody looking afterwards would find them, in order.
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

struct Failing(Arc<Mutex<Option<String>>>);

#[async_trait]
impl Projection<ExampleEvent> for Failing {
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

#[derive(Debug, Default, World)]
pub struct Appending {
    // The store the projecting store stands in front of, and where the transaction an append is made
    // in is begun, as a request's would be.
    pub underlying: Option<Opaque<Underlying>>,
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    pub notes: Option<Opaque<Arc<dyn Notes>>>,
    pub behind: Behind,
    // Kept until the first append, which is when the store is made with them: projections are
    // given to a store when it is made, and a scenario names them after it has asked for one.
    projections: Opaque<Projections>,
    store: Option<Opaque<Store>>,
    // What each example projection was given, by what the scenario calls it, and how many of it
    // the scenario has named.
    deliveries: HashMap<String, Arc<Mutex<Vec<Delivery>>>>,
    named: HashMap<String, usize>,
    pending_events: Vec<ExampleEvent>,
    streams: Vec<Id<AccountKind>>,
    planted: Arc<Mutex<Option<String>>>,
    fails_once: bool,
    failure: Option<Failure>,
}

impl Appending {
    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no event store.")
                .0,
        )
    }

    fn notes(&self) -> Arc<dyn Notes> {
        Arc::clone(&self.notes.as_ref().expect("There is no place for notes.").0)
    }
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

    fn given_to(&self, called: &str) -> Vec<Delivery> {
        self.deliveries
            .get(called)
            .unwrap_or_else(|| panic!("There is no {called}."))
            .lock()
            .expect("the deliveries")
            .clone()
    }

    // Every event given to it, across every append, in the order it was given.
    fn events_given_to(&self, called: &str) -> Vec<String> {
        self.given_to(called)
            .into_iter()
            .flat_map(|delivery| delivery.called)
            .collect()
    }

    fn last_given(&self) -> Delivery {
        self.given_to("projection")
            .pop()
            .expect("The projection was given nothing.")
    }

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

#[given(expr = "a projection that writes the note {string}")]
fn a_projection_that_writes(world: &mut Appending, note: String) {
    let writes = world.notes().writes(&note);
    world.projections.0.push(writes);
}

// The next request fails once its work is done: after the events have been appended and projected,
// and before anything is committed. Once, so that looking afterwards at what was kept is not
// refused the same way.
#[given(expr = "whatever appends the events fails once they are appended")]
fn whatever_appends_fails(world: &mut Appending) {
    world.fails_once = true;
}

#[given(expr = "an event called {string}")]
fn an_event_called(world: &mut Appending, called: String) {
    world.pending_events.push(ExampleEvent { called });
}

// Appending ----------------------------------------------------------------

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

#[then(expr = "the {word} event the projection was given is {string}")]
fn event_given_to_the_projection(world: &mut Appending, which: String, event: String) {
    let position = position_of(&which);
    assert_eq!(
        world.events_given_to("projection").get(position),
        Some(&event)
    );
    world.named("projection", position);
}

#[then(expr = "the {word} event the other projection was given is {string}")]
fn event_given_to_the_other_projection(world: &mut Appending, which: String, event: String) {
    let position = position_of(&which);
    assert_eq!(
        world.events_given_to("other projection").get(position),
        Some(&event)
    );
    world.named("other projection", position);
}

#[then(expr = "the projection was given no other event")]
fn the_projection_was_given_no_other_event(world: &mut Appending) {
    let given = world.events_given_to("projection");
    assert_eq!(
        given.len(),
        world.named.get("projection").copied().unwrap_or(0),
        "It was given {given:?}."
    );
}

#[then(expr = "the projection was given nothing")]
fn the_projection_was_given_nothing(world: &mut Appending) {
    assert!(world.given_to("projection").is_empty());
}

#[then(expr = "the projection was told the stream")]
fn the_projection_was_told_the_stream(world: &mut Appending) {
    assert_eq!(world.last_given().stream, world.stream());
}

#[then(expr = "the projection was told they begin at event {int} of the stream")]
fn the_projection_was_told_they_begin(world: &mut Appending, first: u64) {
    assert_eq!(world.last_given().first_event, first);
}

// What was kept, and what failed -------------------------------------------

// "There" means committed, and so there for anybody who looks.
async fn notes(world: &Appending) -> Vec<String> {
    world.notes().kept().await
}

#[then(expr = "the note {string} is there")]
async fn the_note_is_there(world: &mut Appending, note: String) {
    let notes = notes(world).await;
    assert!(notes.contains(&note), "The notes are {notes:?}.");
}

#[then(expr = "no notes are there")]
async fn no_notes_are_there(world: &mut Appending) {
    assert_eq!(notes(world).await, Vec::<String>::new());
}

#[then(expr = "the stream holds no events")]
async fn the_stream_holds_no_events(world: &mut Appending) {
    let stream = world.stream();
    let transactions = world.transactions();
    let store = world.store();
    let mut events = Vec::new();
    transactions
        .in_transaction(Box::pin(async {
            events = store.get_events(&stream).await?;
            Ok(())
        }))
        .await
        .expect("read");
    assert!(events.is_empty(), "The stream holds {events:?}.");
}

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
