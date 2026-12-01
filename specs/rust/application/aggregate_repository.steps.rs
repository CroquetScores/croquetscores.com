// The steps of aggregate_repository.feature, carried out against the application's repository over
// the Postgres event store. They are in the infrastructure crate's targets and not the application's
// because the feature is written for any store and these run it against the one the application
// keeps its events in, which only the infrastructure may name. Not a harness of cargo's: cucumber
// reads the feature and calls these, and there are no tests besides (AI.md section 1).
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::id::{Id, IdKind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::json;

// A thing that exists only to exercise what every repository of things shares. It can be opened
// with a name and renamed, and that is all.
#[derive(Debug)]
struct Example;

impl IdKind for Example {
    const KIND: &'static str = "thing";
}

#[derive(Debug, Clone)]
enum ThingEvent {
    Opened {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
    Renamed {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
}

#[derive(Debug, Default)]
struct ThingState {
    name: String,
}

impl State for ThingState {
    type Event = ThingEvent;
    type Kind = Example;
    type Error = std::convert::Infallible;

    fn apply(&mut self, event: &ThingEvent) -> Result<(), Self::Error> {
        let (ThingEvent::Opened { name, .. } | ThingEvent::Renamed { name, .. }) = event;
        name.clone_into(&mut self.name);
        Ok(())
    }
}

type Thing = AggregateRoot<ThingState>;

// How the example thing's events are kept: as "opened" and "renamed", saying the name and who
// caused it and when.
struct ThingEvents;

fn unreadable(what: &str) -> Refused {
    Refused::new(
        "EventStore.UnknownEvent",
        format!("A kept event could not be read: {what}."),
    )
}

impl EventRegistry for ThingEvents {
    type Event = ThingEvent;

    fn write_down(&self, event: &ThingEvent) -> Result<KeptEvent, Refused> {
        let (kind, name, by, at) = match event {
            ThingEvent::Opened { name, by, at } => ("opened", name, by, at),
            ThingEvent::Renamed { name, by, at } => ("renamed", name, by, at),
        };
        Ok(KeptEvent {
            name: kind.to_owned(),
            data: json!({ "name": name, "createdBy": by.value(), "occurredAt": at.to_iso_string() }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<ThingEvent, Refused> {
        let text = |key: &str| {
            kept.data
                .get(key)
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| unreadable(key))
        };
        let name = text("name")?.to_owned();
        let by = AccountId::read(text("createdBy")?).map_err(|_| unreadable("createdBy"))?;
        let at = ReadOnlyDate::from_iso_string(text("occurredAt")?)
            .map_err(|_| unreadable("occurredAt"))?;
        match kept.name.as_str() {
            "opened" => Ok(ThingEvent::Opened { name, by, at }),
            "renamed" => Ok(ThingEvent::Renamed { name, by, at }),
            other => Err(unreadable(other)),
        }
    }
}

#[derive(Debug)]
struct RebuildFailed(String);

impl fmt::Display for RebuildFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "A thing could not be rebuilt: {}", self.0)
    }
}

impl std::error::Error for RebuildFailed {}

type Repository = AggregateRepository<ThingState, PostgresEventStore<ThingEvents>>;

// The repository is shown as what it is, since what it holds cannot be.
struct Opaque<T>(T);

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("..")
    }
}

#[derive(Debug, Default, World)]
struct Things {
    database: Option<database::ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    repository: Option<Opaque<Repository>>,
    reader: Option<Opaque<PostgresEventStore<ThingEvents>>>,
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    id: Option<Id<Example>>,
    thing: Option<Thing>,
    copies: HashMap<String, Thing>,
    looked: bool,
    failure: Option<Failure>,
}

impl Things {
    fn who(&self) -> AccountId {
        self.account.clone().expect("No account has been named.")
    }

    fn when(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(self.unit_of_work.as_ref().expect("There is no repository."))
    }

    fn repository(&self) -> &Repository {
        &self.repository.as_ref().expect("There is no repository.").0
    }

    // The example thing's id is the id of the first thing the scenario opened: every scenario here
    // is about one thing, and loading it again is loading that.
    fn id(&self) -> Id<Example> {
        self.id.clone().expect("No example thing has been opened.")
    }

    fn thing(&self) -> &Thing {
        self.thing.as_ref().expect("There is no example thing.")
    }

    async fn load(&self, id: &Id<Example>) -> Option<Thing> {
        let repository = self.repository();
        self.unit_of_work()
            .in_transaction(|| repository.load(id))
            .await
            .expect("loaded")
    }
}

#[given(expr = "an aggregate repository of example things")]
async fn the_repository(world: &mut Things) {
    let database = database::ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    let rebuild = |id: Id<Example>, events: &[ThingEvent]| {
        Thing::rebuilt_from(id, ThingState::default(), events)
            .map_err(|failure| Box::new(RebuildFailed(format!("{failure:?}"))) as Failure)
    };
    world.repository = Some(Opaque(AggregateRepository::new(
        PostgresEventStore::new(Arc::clone(&unit_of_work), ThingEvents),
        rebuild,
    )));
    world.reader = Some(Opaque(PostgresEventStore::new(
        Arc::clone(&unit_of_work),
        ThingEvents,
    )));
    world.unit_of_work = Some(unit_of_work);
    world.database = Some(database);
}

#[given(expr = "the account {string}")]
fn the_account(world: &mut Things, written: String) {
    world.account = Some(AccountId::read(&written).expect("an account"));
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Things, written: String) {
    // The feature writes a moment as the old site's tests do, without the milliseconds.
    let written = written.replace('Z', ".000Z");
    world.moment = Some(ReadOnlyDate::from_iso_string(&written).expect("a moment"));
}

#[given(expr = "a new example thing is opened as {string}")]
fn a_new_example_thing(world: &mut Things, name: String) {
    let mut thing = Thing::new(Id::mint(), ThingState::default());
    thing.record(ThingEvent::Opened {
        name,
        by: world.who(),
        at: world.when(),
    });
    world.thing = Some(thing);
}

#[given(expr = "it is renamed {string}")]
fn it_is_renamed(world: &mut Things, name: String) {
    let (by, at) = (world.who(), world.when());
    world
        .thing
        .as_mut()
        .expect("There is no example thing.")
        .record(ThingEvent::Renamed { name, by, at });
}

#[given(expr = "the {word} copy is renamed {string}")]
fn a_copy_is_renamed(world: &mut Things, which: String, name: String) {
    let (by, at) = (world.who(), world.when());
    world
        .copies
        .get_mut(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."))
        .record(ThingEvent::Renamed { name, by, at });
}

// The thing a scenario is about is never expected to be refused, so a refusal fails the step rather
// than being kept for later: only the copies' saves are ever refused.
#[given(expr = "it is saved")]
#[when(expr = "it is saved")]
async fn it_is_saved(world: &mut Things) {
    let unit_of_work = world.unit_of_work();
    let repository = &world
        .repository
        .as_ref()
        .expect("There is no repository.")
        .0;
    let thing = world.thing.as_mut().expect("There is no example thing.");
    world.id.get_or_insert_with(|| thing.id().clone());
    unit_of_work
        .in_transaction(|| repository.save(thing))
        .await
        .expect("saved");
}

// A save that is refused is kept to be asked about. Only a refusal, though, one the store names by
// code: anything else that goes wrong saving is a fault in the code or the scenario, and fails the
// step rather than being kept and mistaken for the refusal a later step is looking for.
#[given(expr = "the {word} copy is saved")]
#[when(expr = "the {word} copy is saved")]
async fn a_copy_is_saved(world: &mut Things, which: String) {
    let unit_of_work = world.unit_of_work();
    let repository = &world
        .repository
        .as_ref()
        .expect("There is no repository.")
        .0;
    let copy = world
        .copies
        .get_mut(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."));
    if let Err(failure) = unit_of_work.in_transaction(|| repository.save(copy)).await {
        assert!(
            failure.downcast_ref::<Refused>().is_some(),
            "Saving failed rather than being refused: {failure:?}"
        );
        world.failure = Some(failure);
    }
}

#[given(expr = "the example thing is loaded")]
#[when(expr = "the example thing is loaded")]
async fn the_example_thing_is_loaded(world: &mut Things) {
    let loaded = world
        .load(&world.id())
        .await
        .expect("The example thing was not found.");
    world.thing = Some(loaded);
}

#[given(expr = "the example thing is loaded as the {word} copy")]
#[when(expr = "the example thing is loaded as the {word} copy")]
async fn loaded_as_a_copy(world: &mut Things, which: String) {
    let loaded = world
        .load(&world.id())
        .await
        .expect("The example thing was not found.");
    world.copies.insert(which, loaded);
}

#[when(expr = "an example thing nobody saved is loaded")]
async fn a_thing_nobody_saved(world: &mut Things) {
    world.looked = true;
    world.thing = world.load(&Id::mint()).await;
}

#[then(expr = "it is called {string}")]
fn it_is_called(world: &mut Things, name: String) {
    assert_eq!(world.thing().state().name, name);
}

#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut Things) {
    // Not found is only meaningful once something was looked for: a scenario that never loaded has
    // nothing, and should not pass for it.
    assert!(world.looked, "Nothing was loaded.");
    assert!(world.thing.is_none(), "Something was found.");
}

#[then(expr = "it is known by the example thing's id")]
fn it_is_known_by_the_id(world: &mut Things) {
    assert_eq!(world.thing().id(), &world.id());
}

#[then(expr = "it expects its stream to be at version {int}")]
fn it_expects_its_stream_at(world: &mut Things, version: u64) {
    assert_eq!(world.thing().expected_version(), version);
}

#[then(expr = "it has recorded nothing")]
fn it_has_recorded_nothing(world: &mut Things) {
    assert!(world.thing().recorded().is_empty());
}

#[then(expr = "the example thing's stream holds {int} event(s)")]
async fn the_stream_holds(world: &mut Things, count: usize) {
    let reader = &world.reader.as_ref().expect("There is no event store.").0;
    let id = world.id();
    let events = world
        .unit_of_work()
        .in_transaction(|| reader.get_events(id.value()))
        .await
        .expect("read");
    assert_eq!(events.len(), count);
}

#[then(expr = "saving is refused with {string}")]
fn saving_is_refused_with(world: &mut Things, code: String) {
    let failure = world.failure.as_ref().expect("Saving was not refused.");
    let refused = failure.downcast_ref::<Refused>();
    assert_eq!(
        refused.map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

#[then(expr = "the {word} copy has recorded {int} event(s)")]
fn a_copy_has_recorded(world: &mut Things, which: String, count: usize) {
    let copy = world
        .copies
        .get(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."));
    assert_eq!(copy.recorded().len(), count);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Things::cucumber()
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
            "/../../../specs/rust/application/aggregate_repository.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
