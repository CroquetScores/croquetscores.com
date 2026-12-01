// The steps of projecting_event_store.feature, carried out against the application's projecting
// store in front of the Postgres event store. They are in the infrastructure crate's targets and not
// the application's because the feature is written for any store and these run it against the one
// the application keeps its events in, which only the infrastructure may name. Not a harness of
// cargo's: cucumber reads the feature and calls these, and there are no tests besides (AI.md
// section 1).
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::{AccountId, AccountKind};
use croquetscores_domain::id::Id;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::json;

// An event that means nothing, which is the point: it is called something so that a scenario can
// tell which came back where. Every example event is caused by one account at one moment, since
// nothing here reads a clock, any more than the application does.
#[derive(Debug, Clone)]
struct ExampleEvent {
    called: String,
}

const CAUSED_BY: &str = "account/123e4567-e89b-42d3-a456-426614174000";
const HAPPENED_AT: &str = "2026-09-17T09:00:00.000Z";

struct ExampleEvents;

impl EventRegistry for ExampleEvents {
    type Event = ExampleEvent;

    fn write_down(&self, event: &ExampleEvent) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: "example".to_owned(),
            data: json!({ "called": event.called, "createdBy": CAUSED_BY, "occurredAt": HAPPENED_AT }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<ExampleEvent, Refused> {
        let called = kept.data.get("called").and_then(serde_json::Value::as_str);
        match (kept.name.as_str(), called) {
            ("example", Some(called)) => Ok(ExampleEvent {
                called: called.to_owned(),
            }),
            _ => Err(Refused::new(
                "EventStore.UnknownEvent",
                format!("An event kept as \"{}\" could not be read.", kept.name),
            )),
        }
    }
}

type Store = ProjectingEventStore<PostgresEventStore<ExampleEvents>>;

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

// It asks for the connection rather than being handed one, as every real projection will: so what
// it writes is in the transaction the append is in.
struct WritesNote {
    note: String,
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Projection<ExampleEvent> for WritesNote {
    async fn project(
        &self,
        _stream: &str,
        _first_event: u64,
        _events: &[ExampleEvent],
    ) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("insert into notes (note) values ($1)")
            .bind(&self.note)
            .execute(connection.get())
            .await?;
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

// What a field holds is shown as what it is, since what it holds cannot be.
struct Opaque<T>(T);

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("..")
    }
}

type Projections = Vec<Box<dyn Projection<ExampleEvent>>>;

#[derive(Debug, Default, World)]
struct Appending {
    database: Option<database::ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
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

impl Default for Opaque<Projections> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl Appending {
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(
            self.unit_of_work
                .as_ref()
                .expect("There is no event store."),
        )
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
            let store = PostgresEventStore::new(self.unit_of_work(), ExampleEvents);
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

#[given(expr = "an event store with projections")]
async fn the_event_store(world: &mut Appending) {
    let database = database::ScenarioDatabase::create().await;
    world.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
    world.database = Some(database);
}

#[given(expr = "a place to keep notes")]
async fn a_place_to_keep_notes(world: &mut Appending) {
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::raw_sql("create table notes (note text not null)")
        .execute(&mut database.connect().await)
        .await
        .expect("the notes table");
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
    let unit_of_work = world.unit_of_work();
    world
        .projections
        .0
        .push(Box::new(WritesNote { note, unit_of_work }));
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
    let unit_of_work = world.unit_of_work();
    let store = world.store();
    let outcome = unit_of_work
        .in_transaction(|| async {
            store
                .append_events(&stream, expected_version, &events)
                .await?;
            if fails {
                return Err(Box::new(PlantedFailure(
                    "What appended the events failed afterwards.".to_owned(),
                )) as Failure);
            }
            Ok(())
        })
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

// "There" means committed, and so there for anybody who looks: asked on a connection of its own, as
// everybody else would see it, and not on the one that wrote.
async fn notes(world: &Appending) -> Vec<String> {
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query_scalar("select note from notes order by note")
        .fetch_all(&mut database.connect().await)
        .await
        .expect("the notes")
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
    let unit_of_work = world.unit_of_work();
    let store = world.store();
    let events = unit_of_work
        .in_transaction(|| store.get_events(&stream))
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

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Appending::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| world.database.take()) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/projecting_event_store.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
