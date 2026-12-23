//! What stands behind the event store's feature and the Postgres store's, and the steps the second
//! adds to the first: "an event store" is the Postgres store, the one the application keeps its
//! events in, on a database of the scenario's own. The world and the steps every store is held to
//! are the application's (`specs/application/support/ports/events/event_stores.rs`). Included by
//! the steps of both features.
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::{Command, Stamp};
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use cucumber::{given, then, when};
use serde_json::json;
use sqlx::AssertSqlSafe;
use tokio::sync::Barrier;

use crate::database::ScenarioDatabase;
use crate::event_stores::{ExampleEvent, Store, Stores, caused_by, example, happened_at};
use crate::opaque::Opaque;

/// A registry that knows the example kind as "example" and, unless told otherwise, the other kind
/// as "other".
#[derive(Debug, Clone, Copy)]
pub struct Examples {
    knows_the_other_kind: bool,
}

/// The refusal of an event of a kind the store does not know, `what` saying which.
fn unknown(what: &str) -> Refused {
    Refused::new(
        "EventStore.UnknownEvent",
        format!("{what} is not a kind this store knows."),
    )
}

/// The refusal of a kept event whose `key` cannot be read.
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
        let by = AccountId::from_str(text("createdBy")?).map_err(|_| unreadable("createdBy"))?;
        let at =
            ReadOnlyDate::from_str(text("occurredAt")?).map_err(|_| unreadable("occurredAt"))?;
        match kept.name.as_str() {
            "example" => Ok(ExampleEvent::Example { called, by, at }),
            "other" if self.knows_the_other_kind => Ok(ExampleEvent::Other { called, by, at }),
            other => Err(unknown(&format!("\"{other}\""))),
        }
    }
}

/// The example command, which exists to have its handler append to the store inside the
/// command's transaction.
#[derive(Debug)]
struct ExampleCommand {
    stamp: Stamp,
}

impl ExampleCommand {
    /// The example command, asked at the moment the scenarios' events happen.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment is written as a moment is, as `happened_at` says.
    fn asked() -> Self {
        Self {
            stamp: Stamp::new(happened_at(), None),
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

/// The handler that appends the scenario's events, and does whatever else the scenario asked of
/// it.
struct Appends {
    store: Store,
    stream: String,
    events: Vec<ExampleEvent>,
    expecting: u64,
    meeting: Option<Arc<Barrier>>,
    carries_on_when_refused: bool,
    fails_afterwards: bool,
    /// Whether a refused append is followed by reading the stream again in the same command, and
    /// how many events that reading found, or the code it failed with.
    reads_again: bool,
    read_again: Arc<std::sync::Mutex<Option<Result<usize, String>>>>,
}

#[async_trait]
impl CommandHandler for Appends {
    type Command = ExampleCommand;

    /// Appends the scenario's events, and does whatever else the scenario asked of the handler.
    ///
    /// # Panics
    ///
    /// Where a lock on what was read again has been poisoned by a panic while it was held.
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
                let read = self.store.events(&self.stream).await;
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

/// What the infrastructure stood up behind the world: the database the stores keep their events
/// in, the one unit of work every store and transaction is over, and what the scenarios of a
/// command in a transaction put together.
pub struct Kept {
    /// The scenario's database, until it is taken away to be dropped.
    database: Option<ScenarioDatabase>,
    unit_of_work: Arc<UnitOfWork>,
    mediator: Option<Mediator>,
    /// What the scenario has asked of the example command's handler, which is put together when the
    /// handler is registered and changed until the command is sent.
    handler: Option<Appends>,
    read_again: Arc<std::sync::Mutex<Option<Result<usize, String>>>>,
}

impl Kept {
    /// Takes the scenario's database away, to be dropped once the scenario is over.
    pub fn take_database(&mut self) -> Option<ScenarioDatabase> {
        self.database.take()
    }
}

/// What the infrastructure stood up behind the world.
///
/// # Panics
///
/// As `Opaque::get_mut` does: where nothing, or something else, was stood up behind the world.
fn kept(world: &mut Stores) -> &mut Kept {
    world.behind.get_mut::<Kept>()
}

/// The database the stores keep their events in.
///
/// # Panics
///
/// Where nothing, or something else, was stood up behind the world, or there is no database.
fn database(world: &Stores) -> &ScenarioDatabase {
    world
        .behind
        .get::<Kept>()
        .database
        .as_ref()
        .expect("There is no database.")
}

/// The example command's handler, as the scenario has asked it so far.
///
/// # Panics
///
/// Where nothing, or something else, was stood up behind the world, or no handler was registered.
fn handler(world: &mut Stores) -> &mut Appends {
    kept(world)
        .handler
        .as_mut()
        .expect("No handler was registered.")
}

/// A store over the scenario's database and its one unit of work, made the first time anything asks
/// for one.
///
/// # Panics
///
/// Where the database cannot be reached, as `ScenarioDatabase::create` says, or something other
/// than what this file stands up was stood up behind the world.
async fn store_in(world: &mut Stores, knows_the_other_kind: bool) -> Store {
    if world.behind.0.is_none() {
        let database = ScenarioDatabase::create().await;
        let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
        world.transactions = Some(Opaque(Arc::clone(&unit_of_work) as _));
        world.behind.put(Kept {
            database: Some(database),
            unit_of_work,
            mediator: None,
            handler: None,
            read_again: Arc::default(),
        });
    }
    Arc::new(PostgresEventStore::new(
        Arc::clone(&kept(world).unit_of_work),
        Examples {
            knows_the_other_kind,
        },
    ))
}

/// The number the database gave the event at `version` of the scenario's stream.
///
/// # Panics
///
/// Where there is no database, no stream was named, or the database cannot be reached.
async fn number_of(world: &Stores, version: i32) -> Option<i64> {
    sqlx::query_scalar("select id from events where stream_id = $1 and version = $2")
        .bind(world.stream(0))
        .bind(version)
        .fetch_optional(&mut database(world).connect().await)
        .await
        .expect("the events")
}

// The store and its streams --------------------------------------------

/// Stands up an event store in Postgres that knows both kinds of event.
///
/// # Panics
///
/// As `store_in` does: where the scenario's database cannot be made, or where something other than
/// what this file stands up was stood up behind the world.
#[given(expr = "an event store")]
#[given(expr = "an event store in Postgres")]
async fn an_event_store(world: &mut Stores) {
    let store = store_in(world, true).await;
    world.store = Some(Opaque(store));
}

/// Stands up an event store in Postgres that knows the example kind only.
///
/// # Panics
///
/// As `store_in` does: where the scenario's database cannot be made, or where something other than
/// what this file stands up was stood up behind the world.
#[given(expr = "an event store in Postgres that does not know the other kind")]
async fn a_store_without_the_other_kind(world: &mut Stores) {
    let store = store_in(world, false).await;
    world.store = Some(Opaque(store));
}

/// Stands up a second event store in Postgres, over the same database, that knows both kinds of
/// event.
///
/// # Panics
///
/// As `store_in` does: where the scenario's database cannot be made, or where something other than
/// what this file stands up was stood up behind the world.
#[given(expr = "another event store in Postgres")]
async fn another_store(world: &mut Stores) {
    let store = store_in(world, true).await;
    world.other_store = Some(Opaque(store));
}

/// Stands up a second event store in Postgres, over the same database, that knows the example kind
/// only.
///
/// # Panics
///
/// As `store_in` does: where the scenario's database cannot be made, or where something other than
/// what this file stands up was stood up behind the world.
#[given(expr = "another event store in Postgres that does not know the other kind")]
async fn another_store_without_the_other_kind(world: &mut Stores) {
    let store = store_in(world, false).await;
    world.other_store = Some(Opaque(store));
}

/// Sets the scenario's database to keep time in `zone`, and checks it kept the setting.
///
/// # Panics
///
/// Where there is no database behind the world, where it cannot be reached or does not take the
/// setting, or where it does not keep the zone afterwards.
#[given(expr = "the database keeps time in {string}")]
async fn the_database_keeps_time_in(world: &mut Stores, zone: String) {
    let database = database(world);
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

/// Adds an event of the other kind called `called` to those waiting to be appended.
///
/// # Panics
///
/// Never in practice: who caused it and when are written as an id and a moment are.
#[given(expr = "an event of the other kind called {string}")]
fn an_event_of_the_other_kind(world: &mut Stores, called: String) {
    world.pending_events.push(ExampleEvent::Other {
        called,
        by: caused_by(),
        at: happened_at(),
    });
}

/// Adds an event of the example kind called `called` to those waiting to be appended, with a null
/// character after its first letter, which is where what it says holds its name.
///
/// # Panics
///
/// Never in practice: who caused it and when are written as an id and a moment are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "an event called {string} with a null character in what it says")]
fn an_event_with_a_null_character(world: &mut Stores, called: String) {
    let mut letters = called.chars();
    let first: String = letters.next().into_iter().collect();
    world.pending_events.push(ExampleEvent::Example {
        called: format!("{first}\0{}", letters.as_str()),
        by: caused_by(),
        at: happened_at(),
    });
}

/// Kept by writing to the table directly, around the store, so that the order the rows are held in
/// is not the order of their versions.
///
/// # Panics
///
/// Where no stream was named, there is no database, it cannot be reached, or it does not take the
/// row, as it does not where the stream already has an event at `version`. Never where the example
/// is written down, since the examples know it.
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
        .execute(&mut database(world).connect().await)
        .await
        .expect("kept");
}

/// Keeps the event `called` as the stream's first, writing to the table around the store.
///
/// # Panics
///
/// As `kept_around` does: where no stream was named, or where the database cannot be reached or
/// does not take the row.
#[given(expr = "the event {string} is kept as the stream's first, going around the store")]
async fn kept_first(world: &mut Stores, called: String) {
    kept_around(world, &called, 1).await;
}

/// Keeps the event `called` as the stream's second, writing to the table around the store.
///
/// # Panics
///
/// As `kept_around` does: where no stream was named, or where the database cannot be reached or
/// does not take the row.
#[given(expr = "the event {string} is kept as the stream's second, going around the store")]
async fn kept_second(world: &mut Stores, called: String) {
    kept_around(world, &called, 2).await;
}

// What appending adds ------------------------------------------------------

/// Appends the events waiting to the scenario's first stream, expecting it to be empty, with no
/// command underway.
///
/// # Panics
///
/// Where no stream was named, or there is no event store.
#[when(expr = "the events are appended with no command underway")]
async fn appended_with_nothing_underway(world: &mut Stores) {
    let events = std::mem::take(&mut world.pending_events);
    let stream = world.stream(0);
    world.failure = world.store().append_events(&stream, 0, &events).await.err();
}

/// Reads the scenario's first stream back through the other store.
///
/// # Panics
///
/// Where there is no other store, no stream was named, or there is no event store.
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

// A command, in a transaction -------------------------------------------

/// Stands up a mediator whose commands run in a transaction over the scenario's one unit of work.
///
/// # Panics
///
/// Where no event store in Postgres has been stood up behind the world, as `kept` says.
#[given(expr = "a mediator whose commands run in a transaction")]
fn a_mediator_in_a_transaction(world: &mut Stores) {
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(
        &kept(world).unit_of_work,
    )));
    kept(world).mediator = Some(mediator);
}

/// Puts together the example command's handler, appending the events waiting to the first stream,
/// expecting it at `expecting`.
///
/// # Panics
///
/// Where there is no event store, no stream was named, or no event store in Postgres has been stood
/// up behind the world.
#[given(
    expr = "a handler registered for the example command that appends the events expecting version {int}"
)]
fn a_handler_that_appends(world: &mut Stores, expecting: u64) {
    let appends = Appends {
        store: world.store(),
        stream: world.stream(0),
        events: std::mem::take(&mut world.pending_events),
        expecting,
        meeting: None,
        carries_on_when_refused: false,
        fails_afterwards: false,
        reads_again: false,
        read_again: Arc::clone(&kept(world).read_again),
    };
    kept(world).handler = Some(appends);
}

// What a command does that is refused for coming too late and decides again: it reads the thing
// again, in the same command, to decide from what it now finds.
/// Has the handler read the stream again when its append is refused.
///
/// # Panics
///
/// Where no handler was registered, as `handler` says.
#[given(expr = "the handler reads the stream again when its append is refused")]
fn the_handler_reads_again(world: &mut Stores) {
    handler(world).reads_again = true;
}

/// Checks the command refused read the stream again and found `count` events.
///
/// # Panics
///
/// Where no event store in Postgres has been stood up behind the world, where a lock on what was
/// read again has been poisoned by a panic while it was held, or where reading again found anything
/// else.
#[then(expr = "the command refused read the stream again, finding {int} events")]
fn read_again_finding(world: &mut Stores, count: usize) {
    let read = kept(world)
        .read_again
        .lock()
        .expect("what was read again")
        .clone();
    assert_eq!(read, Some(Ok(count)), "Reading it again found {read:?}.");
}

/// Has the handler wait for the other command before appending.
///
/// # Panics
///
/// Where no handler was registered, as `handler` says.
#[given(expr = "the handler waits for the other command before appending")]
fn the_handler_waits(world: &mut Stores) {
    handler(world).meeting = Some(Arc::new(Barrier::new(2)));
}

/// Has the handler carry on when its append is refused.
///
/// # Panics
///
/// Where no handler was registered, as `handler` says.
#[given(expr = "the handler carries on when the append is refused")]
fn the_handler_carries_on(world: &mut Stores) {
    handler(world).carries_on_when_refused = true;
}

/// Has the handler fail after appending the events.
///
/// # Panics
///
/// Where no handler was registered, as `handler` says.
#[given(expr = "the handler fails after appending the events")]
fn the_handler_fails(world: &mut Stores) {
    handler(world).fails_afterwards = true;
}

/// The handler is registered as the command is sent, once the scenario has said all it will of it.
///
/// # Panics
///
/// Where nothing, or something else, was stood up behind the world, there is no mediator, or it
/// already has a handler of the example command.
fn mediator(world: &mut Stores) -> &Mediator {
    let kept = kept(world);
    if let Some(handler) = kept.handler.take() {
        kept.mediator
            .as_mut()
            .expect("There is no mediator.")
            .handle_command(handler)
            .expect("registered");
    }
    kept.mediator.as_ref().expect("There is no mediator.")
}

/// Sends the example command, keeping how it failed.
///
/// # Panics
///
/// As `mediator` does: where nothing, or something else, was stood up behind the world, where there
/// is no mediator, or where it already has a handler of the example command; or where the handler
/// panics, as `Appends::handle` says.
#[when(expr = "the example command is sent")]
async fn the_example_command_is_sent(world: &mut Stores) {
    let outcome = mediator(world).send(ExampleCommand::asked()).await;
    world.failure = outcome.err();
}

/// The other append is made on a connection of its own, in a transaction that holds the stream's
/// next version, not yet kept, while the command is sent. So the command finds the stream where it
/// expected, and its insert waits on the other's key until the other is kept, and is refused then:
/// the race, made certain rather than left to which request is quicker.
///
/// # Panics
///
/// Where there is no database, or it cannot be reached or does not take what is asked of it; where
/// no stream was named; as `mediator` does; or where the command is never seen waiting on the
/// other's key.
#[when(expr = "the example command is sent while another append to the stream is underway")]
async fn sent_while_another_appends(world: &mut Stores) {
    let mut other = database(world).connect().await;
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
    let mut watching = database(world).connect().await;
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

/// Sends two example commands at the same time, keeping the first failure.
///
/// # Panics
///
/// As `mediator` does: where nothing, or something else, was stood up behind the world, where there
/// is no mediator, or where it already has a handler of the example command; or where the handler
/// panics, as `Appends::handle` says.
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

/// Checks the first event read back is of the example kind.
///
/// # Panics
///
/// Where nothing has been read back, or the first event is not of the example kind.
#[then(expr = "the first event is of the example kind")]
fn first_is_of_the_example_kind(world: &mut Stores) {
    assert!(matches!(
        world.read_back().first(),
        Some(ExampleEvent::Example { .. })
    ));
}

/// Checks the second event read back is of the other kind.
///
/// # Panics
///
/// Where nothing has been read back, or the second event is not of the other kind.
#[then(expr = "the second event is of the other kind")]
fn second_is_of_the_other_kind(world: &mut Stores) {
    assert!(matches!(
        world.read_back().get(1),
        Some(ExampleEvent::Other { .. })
    ));
}

/// Checks reading the stream back was refused with `code`.
///
/// # Panics
///
/// Where reading it back was accepted, failed rather than being refused, or was refused with
/// another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "reading it back is refused with {string}")]
fn reading_it_back_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("reading it back"), code);
}

/// Checks sending one of the commands was refused with `code`.
///
/// # Panics
///
/// Where every command was accepted, or one failed rather than being refused, or was refused with
/// another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "sending one of them is refused with {string}")]
fn sending_one_is_refused_with(world: &mut Stores, code: String) {
    assert_eq!(world.code_of_failure("each of them"), code);
}

/// Checks the database numbered the stream's first event.
///
/// # Panics
///
/// As `number_of` does: where there is no database, no stream was named, or the database cannot be
/// reached; or where the first event has no number.
#[then(expr = "the first event of the stream is numbered")]
async fn the_first_is_numbered(world: &mut Stores) {
    assert!(number_of(world, 1).await.is_some(), "It has no number.");
}

/// Checks the database numbered the stream's second event after its first.
///
/// # Panics
///
/// As `number_of` does: where there is no database, no stream was named, or the database cannot be
/// reached; or where either has no number, or the second's is not after the first's.
#[then(expr = "the second event of the stream is numbered after the first")]
async fn the_second_is_numbered_after(world: &mut Stores) {
    let first = number_of(world, 1).await.expect("The first has no number.");
    let second = number_of(world, 2)
        .await
        .expect("The second has no number.");
    assert!(second > first, "{second} is not after {first}.");
}
