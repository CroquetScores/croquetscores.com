// The world and the steps of the event store's feature and the Postgres store's, which is held to
// every scenario of the first and adds its own: so they are written in the same words, and each step
// is defined once, here. What stands behind "an event store" is the Postgres store, the one the
// application keeps its events in. Included by the steps of both features.
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::command::{Command, Stamp};
use croquetscores_application::command_handler::CommandHandler;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::accounts::account::{AccountId, AccountKind};
use croquetscores_domain::id::Id;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::json;
use sqlx::AssertSqlSafe;
use tokio::sync::Barrier;

use crate::database::ScenarioDatabase;

// The example kinds of event. They mean nothing, which is the point: each is called something so
// that a scenario can tell which came back where, and two kinds let it tell kinds apart. Every
// example event is caused by one account at one moment, since nothing here reads a clock.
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

fn caused_by() -> AccountId {
    AccountId::read(CAUSED_BY).expect("an account")
}

fn happened_at() -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(HAPPENED_AT).expect("a moment")
}

fn example(called: &str) -> ExampleEvent {
    ExampleEvent::Example {
        called: called.to_owned(),
        by: caused_by(),
        at: happened_at(),
    }
}

impl ExampleEvent {
    fn called(&self) -> &str {
        let (Self::Example { called, .. } | Self::Other { called, .. }) = self;
        called
    }

    fn stamp(&self) -> (&AccountId, ReadOnlyDate) {
        let (Self::Example { by, at, .. } | Self::Other { by, at, .. }) = self;
        (by, *at)
    }
}

/// A registry that knows the example kind as "example" and, unless told otherwise, the other kind as
/// "other".
#[derive(Debug, Clone, Copy)]
pub struct Examples {
    knows_the_other_kind: bool,
}

fn unknown(what: &str) -> Refused {
    Refused::new(
        "EventStore.UnknownEvent",
        format!("{what} is not a kind this store knows."),
    )
}

fn unreadable(key: &str) -> Refused {
    Refused::new(
        "EventRegistry.Unreadable",
        format!("A kept event has no {key} that can be read."),
    )
}

impl EventRegistry for Examples {
    type Event = ExampleEvent;

    fn write_down(&self, event: &ExampleEvent) -> Result<KeptEvent, Refused> {
        let name = match event {
            ExampleEvent::Example { .. } => "example",
            ExampleEvent::Other { .. } if self.knows_the_other_kind => "other",
            ExampleEvent::Other { .. } => return Err(unknown("The other kind")),
        };
        let (by, at) = event.stamp();
        Ok(KeptEvent {
            name: name.to_owned(),
            data: json!({ "called": event.called(), "createdBy": by.value(), "occurredAt": at.to_iso_string() }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<ExampleEvent, Refused> {
        let text = |key: &str| {
            kept.data
                .get(key)
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| unreadable(key))
        };
        let called = text("called")?.to_owned();
        let by = AccountId::read(text("createdBy")?).map_err(|_| unreadable("createdBy"))?;
        let at = ReadOnlyDate::from_iso_string(text("occurredAt")?)
            .map_err(|_| unreadable("occurredAt"))?;
        match kept.name.as_str() {
            "example" => Ok(ExampleEvent::Example { called, by, at }),
            "other" if self.knows_the_other_kind => Ok(ExampleEvent::Other { called, by, at }),
            other => Err(unknown(&format!("\"{other}\""))),
        }
    }
}

type Store = PostgresEventStore<Examples>;

// The example command, which exists to have its handler append to the store inside the command's
// transaction.
#[derive(Debug)]
struct ExampleCommand {
    stamp: Stamp,
}

impl ExampleCommand {
    fn asked() -> Self {
        Self {
            stamp: Stamp::new(Some(happened_at()), None).expect("a stamp"),
        }
    }
}

impl Command for ExampleCommand {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The failure a handler is made to give after it has appended.
#[derive(Debug)]
struct PlantedFailure;

impl fmt::Display for PlantedFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the example command's handler failed")
    }
}

impl std::error::Error for PlantedFailure {}

// The handler that appends the scenario's events, and does whatever else the scenario asked of it.
struct Appends {
    store: Arc<Store>,
    stream: String,
    events: Vec<ExampleEvent>,
    expecting: u64,
    meeting: Option<Arc<Barrier>>,
    carries_on_when_refused: bool,
    fails_afterwards: bool,
    // Whether a refused append is followed by reading the stream again in the same command, and how
    // many events that reading found, or the code it failed with.
    reads_again: bool,
    read_again: Arc<std::sync::Mutex<Option<Result<usize, String>>>>,
}

#[async_trait]
impl CommandHandler for Appends {
    type Command = ExampleCommand;

    async fn handle(&self, _command: &ExampleCommand) -> Result<(), Failure> {
        if let Some(meeting) = &self.meeting {
            meeting.wait().await;
        }
        if let Err(failure) = self
            .store
            .append_events(&self.stream, self.expecting, &self.events)
            .await
        {
            if self.reads_again {
                let read = self.store.get_events(&self.stream).await;
                *self.read_again.lock().expect("what was read again") = Some(
                    read.map(|events| events.len())
                        .map_err(|failure| failure.to_string()),
                );
            }
            let carries_on =
                self.carries_on_when_refused && failure.downcast_ref::<Refused>().is_some();
            if !carries_on {
                return Err(failure);
            }
        }
        if self.fails_afterwards {
            return Err(Box::new(PlantedFailure));
        }
        Ok(())
    }
}

// What a field holds is shown as what it is, since what it holds cannot be.
pub struct Opaque<T>(T);

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("..")
    }
}

#[derive(Debug, Default, World)]
pub struct Stores {
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    store: Option<Opaque<Arc<Store>>>,
    other_store: Option<Opaque<Arc<Store>>>,
    streams: Vec<Id<AccountKind>>,
    pending_events: Vec<ExampleEvent>,
    read_back: Option<Vec<ExampleEvent>>,
    read_checked: usize,
    failure: Option<Failure>,
    mediator: Option<Mediator>,
    // What the scenario has asked of the example command's handler, which is put together when the
    // handler is registered and changed until the command is sent.
    handler: Option<Opaque<Appends>>,
    read_again: Arc<std::sync::Mutex<Option<Result<usize, String>>>>,
}

impl Stores {
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(
            self.unit_of_work
                .as_ref()
                .expect("There is no event store."),
        )
    }

    fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store.as_ref().expect("There is no event store.").0)
    }

    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("There is no database.")
    }

    fn stream(&self, which: usize) -> String {
        self.streams
            .get(which)
            .expect("No stream was named.")
            .value()
            .to_owned()
    }

    fn handler(&mut self) -> &mut Appends {
        &mut self.handler.as_mut().expect("No handler was registered.").0
    }

    // A store over the scenario's database and its one unit of work, made the first time anything
    // asks for one.
    async fn store_in(&mut self, knows_the_other_kind: bool) -> Arc<Store> {
        if self.database.is_none() {
            let database = ScenarioDatabase::create().await;
            self.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
            self.database = Some(database);
        }
        Arc::new(PostgresEventStore::new(
            self.unit_of_work(),
            Examples {
                knows_the_other_kind,
            },
        ))
    }

    async fn append(&mut self, stream: usize, expecting: u64) {
        let events = std::mem::take(&mut self.pending_events);
        let stream = self.stream(stream);
        let store = self.store();
        self.failure = self
            .unit_of_work()
            .in_transaction(|| async { store.append_events(&stream, expecting, &events).await })
            .await
            .err();
    }

    async fn read(&mut self, store: Arc<Store>, stream: usize) {
        // Nothing is left from an earlier read, so a read that fails is never mistaken for one that
        // found nothing.
        self.read_back = None;
        let stream = self.stream(stream);
        match self
            .unit_of_work()
            .in_transaction(|| async { store.get_events(&stream).await })
            .await
        {
            Ok(events) => self.read_back = Some(events),
            Err(failure) => self.failure = Some(failure),
        }
        self.read_checked = 0;
    }

    fn read_back(&self) -> &[ExampleEvent] {
        self.read_back
            .as_deref()
            .expect("Nothing has been read back.")
    }

    fn current(&self) -> &ExampleEvent {
        assert!(self.read_checked > 0, "No event has been named yet.");
        &self.read_back()[self.read_checked - 1]
    }

    // The number the database gave the event at `version` of the scenario's stream.
    async fn number_of(&self, version: i32) -> Option<i64> {
        sqlx::query_scalar("select id from events where stream_id = $1 and version = $2")
            .bind(self.stream(0))
            .bind(version)
            .fetch_optional(&mut self.database().connect().await)
            .await
            .expect("the events")
    }

    fn code_of_failure(&self, what: &str) -> &'static str {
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

#[given(expr = "an event store")]
#[given(expr = "an event store in Postgres")]
async fn an_event_store(world: &mut Stores) {
    let store = world.store_in(true).await;
    world.store = Some(Opaque(store));
}

#[given(expr = "an event store in Postgres that does not know the other kind")]
async fn a_store_without_the_other_kind(world: &mut Stores) {
    let store = world.store_in(false).await;
    world.store = Some(Opaque(store));
}

#[given(expr = "another event store in Postgres")]
async fn another_store(world: &mut Stores) {
    let store = world.store_in(true).await;
    world.other_store = Some(Opaque(store));
}

#[given(expr = "another event store in Postgres that does not know the other kind")]
async fn another_store_without_the_other_kind(world: &mut Stores) {
    let store = world.store_in(false).await;
    world.other_store = Some(Opaque(store));
}

#[given(expr = "the database keeps time in {string}")]
async fn the_database_keeps_time_in(world: &mut Stores, zone: String) {
    let database = world.database();
    let mut connection = database.connect().await;
    let (name, quoted): (String, String) =
        sqlx::query_as("select quote_ident($1), quote_literal($2)")
            .bind(database.name())
            .bind(&zone)
            .fetch_one(&mut connection)
            .await
            .expect("quoted");
    // Quoted by the database itself, and so vouched for.
    sqlx::raw_sql(AssertSqlSafe(format!(
        "alter database {name} set timezone to {quoted}"
    )))
    .execute(&mut connection)
    .await
    .expect("the time zone");
    // Asked of what the database keeps, and not of a session: sqlx sets every session's zone to UTC
    // as it connects, whatever the database keeps, which is one of the ways a moment comes back as
    // the moment it was, and would make a session's answer say nothing of the database.
    let kept: Vec<String> = sqlx::query_scalar(
        "select unnest(setconfig) from pg_db_role_setting
          where setdatabase = (select oid from pg_database where datname = $1)",
    )
    .bind(database.name())
    .fetch_all(&mut connection)
    .await
    .expect("the settings");
    assert!(
        kept.contains(&format!("TimeZone={zone}")),
        "The database did not take the zone: {kept:?}"
    );
}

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

#[given(expr = "an event of the other kind called {string}")]
fn an_event_of_the_other_kind(world: &mut Stores, called: String) {
    world.pending_events.push(ExampleEvent::Other {
        called,
        by: caused_by(),
        at: happened_at(),
    });
}

// Kept by writing to the table directly, around the store, so that the order the rows are held in
// is not the order of their versions.
async fn kept_around(world: &mut Stores, called: &str, version: i32) {
    let kept = Examples {
        knows_the_other_kind: true,
    }
    .write_down(&example(called))
    .expect("written down");
    sqlx::query("insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)")
        .bind(world.stream(0))
        .bind(version)
        .bind(&kept.name)
        .bind(&kept.data)
        .execute(&mut world.database().connect().await)
        .await
        .expect("kept");
}

#[given(expr = "the event {string} is kept as the stream's first, going around the store")]
async fn kept_first(world: &mut Stores, called: String) {
    kept_around(world, &called, 1).await;
}

#[given(expr = "the event {string} is kept as the stream's second, going around the store")]
async fn kept_second(world: &mut Stores, called: String) {
    kept_around(world, &called, 2).await;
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

#[when(expr = "the events are appended with no command underway")]
async fn appended_with_nothing_underway(world: &mut Stores) {
    let events = std::mem::take(&mut world.pending_events);
    let stream = world.stream(0);
    world.failure = world.store().append_events(&stream, 0, &events).await.err();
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

#[when(expr = "the stream is read back through the other store")]
async fn read_back_through_the_other_store(world: &mut Stores) {
    let store = Arc::clone(
        &world
            .other_store
            .as_ref()
            .expect("There is no other store.")
            .0,
    );
    world.read(store, 0).await;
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

// A command, in a transaction -------------------------------------------

#[given(expr = "a mediator whose commands run in a transaction")]
fn a_mediator_in_a_transaction(world: &mut Stores) {
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(TransactionBehaviour::new(world.unit_of_work()));
    world.mediator = Some(mediator);
}

#[given(
    expr = "a handler registered for the example command that appends the events expecting version {int}"
)]
fn a_handler_that_appends(world: &mut Stores, expecting: u64) {
    world.handler = Some(Opaque(Appends {
        store: world.store(),
        stream: world.stream(0),
        events: std::mem::take(&mut world.pending_events),
        expecting,
        meeting: None,
        carries_on_when_refused: false,
        fails_afterwards: false,
        reads_again: false,
        read_again: Arc::clone(&world.read_again),
    }));
}

// What a command does that is refused for coming too late and decides again: it reads the thing
// again, in the same command, to decide from what it now finds.
#[given(expr = "the handler reads the stream again when its append is refused")]
fn the_handler_reads_again(world: &mut Stores) {
    world.handler().reads_again = true;
}

#[then(expr = "the command refused read the stream again, finding {int} events")]
fn read_again_finding(world: &mut Stores, count: usize) {
    let read = world
        .read_again
        .lock()
        .expect("what was read again")
        .clone();
    assert_eq!(read, Some(Ok(count)), "Reading it again found {read:?}.");
}

#[given(expr = "the handler waits for the other command before appending")]
fn the_handler_waits(world: &mut Stores) {
    world.handler().meeting = Some(Arc::new(Barrier::new(2)));
}

#[given(expr = "the handler carries on when the append is refused")]
fn the_handler_carries_on(world: &mut Stores) {
    world.handler().carries_on_when_refused = true;
}

#[given(expr = "the handler fails after appending the events")]
fn the_handler_fails(world: &mut Stores) {
    world.handler().fails_afterwards = true;
}

// The handler is registered as the command is sent, once the scenario has said all it will of it.
fn mediator(world: &mut Stores) -> &Mediator {
    if let Some(Opaque(handler)) = world.handler.take() {
        world
            .mediator
            .as_mut()
            .expect("There is no mediator.")
            .handle_command(handler)
            .expect("registered");
    }
    world.mediator.as_ref().expect("There is no mediator.")
}

#[when(expr = "the example command is sent")]
async fn the_example_command_is_sent(world: &mut Stores) {
    let outcome = mediator(world).send(ExampleCommand::asked()).await;
    world.failure = outcome.err();
}

// The other append is made on a connection of its own, in a transaction that holds the stream's
// next version, not yet kept, while the command is sent. So the command finds the stream where it
// expected, and its insert waits on the other's key until the other is kept, and is refused then:
// the race, made certain rather than left to which request is quicker.
#[when(expr = "the example command is sent while another append to the stream is underway")]
async fn sent_while_another_appends(world: &mut Stores) {
    let mut other = world.database().connect().await;
    sqlx::raw_sql("begin")
        .execute(&mut other)
        .await
        .expect("begun");
    let kept = Examples {
        knows_the_other_kind: true,
    }
    .write_down(&example("the other's"))
    .expect("written down");
    sqlx::query("insert into events (stream_id, version, name, data) values ($1, 3, $2, $3)")
        .bind(world.stream(0))
        .bind(&kept.name)
        .bind(&kept.data)
        .execute(&mut other)
        .await
        .expect("the other's event");
    let mut watching = world.database().connect().await;
    let mediator = mediator(world);
    // Kept only once the command is seen waiting on the other's key, so that the command is refused
    // by the key and not by its check of the version, which is the path being asked about. A
    // command never seen waiting fails the scenario, rather than passing without asking it.
    let keeping_the_other = async {
        let mut waited = false;
        for _ in 0..500 {
            let waiting: i64 =
                sqlx::query_scalar("select count(*) from pg_locks where not granted")
                    .fetch_one(&mut watching)
                    .await
                    .expect("the locks");
            if waiting > 0 {
                waited = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        sqlx::raw_sql("commit")
            .execute(&mut other)
            .await
            .expect("kept");
        assert!(
            waited,
            "The command was never seen waiting on the other's key."
        );
    };
    let (sent, ()) = tokio::join!(mediator.send(ExampleCommand::asked()), keeping_the_other);
    world.failure = sent.err();
}

#[when(expr = "two example commands are sent at the same time")]
async fn two_commands_at_once(world: &mut Stores) {
    let mediator = mediator(world);
    let (first, second) = tokio::join!(
        mediator.send(ExampleCommand::asked()),
        mediator.send(ExampleCommand::asked())
    );
    world.failure = first.err().or(second.err());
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

#[then(expr = "the first event is of the example kind")]
fn first_is_of_the_example_kind(world: &mut Stores) {
    assert!(matches!(
        world.read_back().first(),
        Some(ExampleEvent::Example { .. })
    ));
}

#[then(expr = "the second event is of the other kind")]
fn second_is_of_the_other_kind(world: &mut Stores) {
    assert!(matches!(
        world.read_back().get(1),
        Some(ExampleEvent::Other { .. })
    ));
}

#[then(expr = "appending is refused with {string}")]
fn appending_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("the append"), code);
}

#[then(expr = "reading it back is refused with {string}")]
fn reading_it_back_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("reading it back"), code);
}

#[then(expr = "sending one of them is refused with {string}")]
fn sending_one_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("each of them"), code);
}

#[then(expr = "appending is accepted")]
fn appending_is_accepted(world: &mut Stores) {
    assert!(
        world.failure.is_none(),
        "It was refused: {:?}",
        world.failure
    );
}

#[then(expr = "the first event of the stream is numbered")]
async fn the_first_is_numbered(world: &mut Stores) {
    assert!(world.number_of(1).await.is_some(), "It has no number.");
}

#[then(expr = "the second event of the stream is numbered after the first")]
async fn the_second_is_numbered_after(world: &mut Stores) {
    let first = world.number_of(1).await.expect("The first has no number.");
    let second = world.number_of(2).await.expect("The second has no number.");
    assert!(second > first, "{second} is not after {first}.");
}
