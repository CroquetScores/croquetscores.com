//! The world and the steps of the transaction behaviours' features: commands run in a transaction
//! they write in, and queries in a read-only one. Both are written with example requests whose
//! handlers do whatever the scenario says, in the order it says it, and record which connection
//! they ran on, so that a scenario can say two things ran in one transaction or did not. Included
//! by the steps of both features.
// The application's own, so that what a world holds is shown one way across the layers. Only
// `Opaque` of it is used here.
#[path = "../../../application/support/competitions/opaque.rs"]
#[allow(dead_code)]
mod opaque;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::behaviour::{About, Behaviour, Next, Outcome, Request};
use croquetscores_application::mediator::command::{Command, Stamp};
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::query::Query;
use croquetscores_application::mediator::query_handler::QueryHandler;
use croquetscores_application::ports::event_store::EventStore;
use croquetscores_application::ports::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use cucumber::{World, given, then, when};
use serde_json::json;
use tokio::sync::Barrier;

use crate::database::ScenarioDatabase;

/// The moment the scenarios' requests are asked at.
///
/// # Panics
///
/// Never in practice: the moment is written as a moment is.
fn asked_at() -> ReadOnlyDate {
    ReadOnlyDate::from_str("2026-09-17T09:00:00.000Z").expect("a moment")
}

#[derive(Debug)]
struct ExampleCommand {
    stamp: Stamp,
    runs_its_own: bool,
}

impl Command for ExampleCommand {
    type Answer = String;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    fn runs_its_own_transactions(&self) -> bool {
        self.runs_its_own
    }
}

#[derive(Debug)]
struct OtherCommand {
    stamp: Stamp,
    runs_its_own: bool,
}

impl Command for OtherCommand {
    type Answer = String;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    fn runs_its_own_transactions(&self) -> bool {
        self.runs_its_own
    }
}

#[derive(Debug)]
struct ExampleQuery;

impl Query for ExampleQuery {
    type Answer = String;
}

/// The failure a handler is made to give, which a scenario recognises as its own.
#[derive(Debug)]
struct PlantedFailure;

impl std::fmt::Display for PlantedFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the handler failed")
    }
}

impl std::error::Error for PlantedFailure {}

/// What the handlers and the projection saw, shared with the world.
#[derive(Debug, Default)]
struct Seen {
    command_connections: Vec<i32>,
    query_connections: Vec<i32>,
    projection_connection: Option<i32>,
    reader_connection: Option<i32>,
    handler_found_the_note: Option<bool>,
    found_underway: Option<bool>,
    query_found_the_note: Option<bool>,
    second_read: Option<Vec<String>>,
    other_called: bool,
}

type Shared = Arc<Mutex<Seen>>;

/// What a command's handler does, in the order the scenario said it.
#[derive(Debug, Clone)]
enum Action {
    WriteNote(String),
    LookOnAnotherConnection,
    Append,
    SendTheOther,
    AskTheQuery,
    LookForATransaction,
    WaitForBoth,
    LeaveTheConnectionHeld,
    Fail,
}

/// What a query's handler does.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own, not a state of one thing"
)]
struct QueryPlan {
    answer: String,
    fails: bool,
    looks_for_the_note: bool,
    reads_twice: bool,
    writes: Option<String>,
    waits_for_both: bool,
    asks_a_reader: bool,
}

/// The number Postgres knows the request's connection by.
async fn backend_of(unit_of_work: &UnitOfWork) -> Result<i32, Failure> {
    let mut connection = unit_of_work.connection()?;
    Ok(sqlx::query_scalar("select pg_backend_pid()")
        .fetch_one(connection.get())
        .await?)
}

/// Writes `note` on the request's connection.
async fn write_note(unit_of_work: &UnitOfWork, note: &str) -> Result<(), Failure> {
    let mut connection = unit_of_work.connection()?;
    sqlx::query("insert into notes (note) values ($1)")
        .bind(note)
        .execute(connection.get())
        .await?;
    Ok(())
}

/// The notes, in order, as the request's connection reads them.
async fn read_notes(unit_of_work: &UnitOfWork) -> Result<Vec<String>, Failure> {
    let mut connection = unit_of_work.connection()?;
    Ok(sqlx::query_scalar("select note from notes order by note")
        .fetch_all(connection.get())
        .await?)
}

/// The example events the projection is given: one kind, which means nothing.
struct Examples;

impl EventRegistry for Examples {
    type Event = String;

    fn write_down(&self, event: &String) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: "example".to_owned(),
            data: json!({ "called": event }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<String, Refused> {
        Ok(kept.data["called"].as_str().unwrap_or_default().to_owned())
    }
}

/// A projection that writes its note, and records the connection it wrote on.
struct WritesItsNote {
    note: String,
    unit_of_work: Arc<UnitOfWork>,
    seen: Shared,
}

#[async_trait]
impl Projection<String> for WritesItsNote {
    /// Writes the projection's note, and records the connection it wrote on.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    async fn project(
        &self,
        _stream: &str,
        _first_event: u64,
        _events: &[String],
    ) -> Result<(), Failure> {
        let backend = backend_of(&self.unit_of_work).await?;
        self.seen
            .lock()
            .expect("what was seen")
            .projection_connection = Some(backend);
        write_note(&self.unit_of_work, &self.note).await
    }
}

type Store = ProjectingEventStore<PostgresEventStore<Examples>>;

struct ExampleCommandHandler {
    unit_of_work: Arc<UnitOfWork>,
    database: String,
    seen: Shared,
    answer: String,
    actions: Vec<Action>,
    store: Option<Arc<Store>>,
    meeting: Arc<Barrier>,
    mediator: Arc<OnceLock<Weak<Mediator>>>,
    other_runs_its_own: bool,
}

#[async_trait]
impl CommandHandler for ExampleCommandHandler {
    type Command = ExampleCommand;

    /// Does what the scenario said the handler does, in the order it said it, and answers as it
    /// said.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held, the scenario
    /// has the handler append with no projection said, or the mediator is gone before the handler
    /// sends to it.
    async fn handle(&self, _command: &ExampleCommand) -> Result<String, Failure> {
        // The connection it is running on, where it is running on one.
        if let Ok(backend) = backend_of(&self.unit_of_work).await {
            self.seen
                .lock()
                .expect("what was seen")
                .command_connections
                .push(backend);
        }
        for action in &self.actions {
            match action {
                Action::WriteNote(note) => write_note(&self.unit_of_work, note).await?,
                Action::LookOnAnotherConnection => {
                    use sqlx::Connection as _;
                    let mut another = sqlx::PgConnection::connect(&self.database).await?;
                    let notes: Vec<String> = sqlx::query_scalar("select note from notes")
                        .fetch_all(&mut another)
                        .await?;
                    self.seen
                        .lock()
                        .expect("what was seen")
                        .handler_found_the_note = Some(!notes.is_empty());
                }
                Action::Append => {
                    let store = self.store.as_ref().expect("a projection");
                    store
                        .append_events(
                            croquetscores_domain::accounts::account::AccountId::mint().uuid(),
                            0,
                            &["opened".to_owned()],
                        )
                        .await?;
                }
                Action::SendTheOther => {
                    let mediator = self
                        .mediator
                        .get()
                        .and_then(Weak::upgrade)
                        .expect("the mediator");
                    let other = OtherCommand {
                        stamp: Stamp::new(asked_at(), None),
                        runs_its_own: self.other_runs_its_own,
                    };
                    mediator.send(other).await?;
                }
                Action::AskTheQuery => {
                    let mediator = self
                        .mediator
                        .get()
                        .and_then(Weak::upgrade)
                        .expect("the mediator");
                    mediator.query(ExampleQuery).await?;
                }
                Action::LookForATransaction => {
                    let underway = self.unit_of_work.connection().is_ok();
                    self.seen.lock().expect("what was seen").found_underway = Some(underway);
                }
                Action::WaitForBoth => {
                    meet(&self.meeting).await?;
                }
                Action::LeaveTheConnectionHeld => {
                    // Held by a task the handler leaves running, as work started during a request
                    // and not waited for would hold it, and let go of a moment after the request
                    // has finished, so that the transaction on it is rolled back. Nothing waits for
                    // the task: discarding the scenario's database closes its pool first, which
                    // waits for every connection to come back.
                    let connection = self.unit_of_work.connection()?;
                    tokio::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                        drop(connection);
                    });
                }
                Action::Fail => return Err(Box::new(PlantedFailure)),
            }
        }
        Ok(self.answer.clone())
    }
}

struct OtherCommandHandler {
    seen: Shared,
}

#[async_trait]
impl CommandHandler for OtherCommandHandler {
    type Command = OtherCommand;

    /// Records that the other command was handled.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    async fn handle(&self, _command: &OtherCommand) -> Result<String, Failure> {
        self.seen.lock().expect("what was seen").other_called = true;
        Ok("handled".to_owned())
    }
}

struct ExampleQueryHandler {
    unit_of_work: Arc<UnitOfWork>,
    database: String,
    seen: Shared,
    plan: QueryPlan,
    between_reads: Option<String>,
    meeting: Arc<Barrier>,
}

#[async_trait]
impl QueryHandler for ExampleQueryHandler {
    type Query = ExampleQuery;

    /// Does what the scenario said the query's handler does, and answers as it said.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    async fn handle(&self, _query: &ExampleQuery) -> Result<String, Failure> {
        let backend = backend_of(&self.unit_of_work).await?;
        self.seen
            .lock()
            .expect("what was seen")
            .query_connections
            .push(backend);
        if self.plan.waits_for_both {
            meet(&self.meeting).await?;
        }
        if self.plan.asks_a_reader {
            let reader = backend_of(&self.unit_of_work).await?;
            self.seen.lock().expect("what was seen").reader_connection = Some(reader);
        }
        if self.plan.looks_for_the_note {
            let notes = read_notes(&self.unit_of_work).await?;
            self.seen
                .lock()
                .expect("what was seen")
                .query_found_the_note = Some(!notes.is_empty());
        }
        if self.plan.reads_twice {
            read_notes(&self.unit_of_work).await?;
            if let Some(note) = &self.between_reads {
                use sqlx::Connection as _;
                let mut another = sqlx::PgConnection::connect(&self.database).await?;
                sqlx::query("insert into notes (note) values ($1)")
                    .bind(note)
                    .execute(&mut another)
                    .await?;
            }
            let second = read_notes(&self.unit_of_work).await?;
            self.seen.lock().expect("what was seen").second_read = Some(second);
        }
        if let Some(note) = &self.plan.writes {
            write_note(&self.unit_of_work, note).await?;
        }
        if self.plan.fails {
            return Err(Box::new(PlantedFailure));
        }
        Ok(self.plan.answer.clone())
    }
}

/// Breaks a constraint that is checked only when the transaction commits, so that the commit fails.
struct BreaksItsConstraint {
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Behaviour for BreaksItsConstraint {
    /// Lets the request be served, then breaks a constraint that is checked only when it commits.
    async fn invoke<'a>(&self, _request: &'a Request, _about: About, next: Next<'a>) -> Outcome {
        let answer = next().await?;
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("insert into held_back (id) values (1), (1)")
            .execute(connection.get())
            .await?;
        Ok(answer)
    }
}

/// Takes the request's connection away when the handler fails, from another connection, so that
/// rolling back has nothing to roll back on.
struct TakesTheConnectionAway {
    unit_of_work: Arc<UnitOfWork>,
    database: String,
}

#[async_trait]
impl Behaviour for TakesTheConnectionAway {
    /// Lets the request be served, and takes its connection away where it failed.
    async fn invoke<'a>(&self, _request: &'a Request, _about: About, next: Next<'a>) -> Outcome {
        let outcome = next().await;
        if outcome.is_err() {
            use sqlx::Connection as _;
            let backend = backend_of(&self.unit_of_work).await?;
            let mut another = sqlx::PgConnection::connect(&self.database).await?;
            sqlx::query("select pg_terminate_backend($1)")
                .bind(backend)
                .execute(&mut another)
                .await?;
        }
        outcome
    }
}

/// Waits for the other request, or fails where it never comes, so that a request that failed before
/// it got here fails the scenario rather than leaving the other waiting for ever.
async fn meet(meeting: &Barrier) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), meeting.wait())
        .await
        .map(|_| ())
        .map_err(|_| "The other request never came.".into())
}

use opaque::Opaque;

#[derive(Debug, Default, World)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own, not a state of one thing"
)]
pub struct Transacting {
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    commands_in_a_transaction: bool,
    queries_read_only: bool,
    // What the scenario has said of the handlers, until the mediator is put together with them.
    command_answer: Option<String>,
    command_actions: Option<Vec<Action>>,
    other_command: bool,
    runs_its_own: bool,
    other_runs_its_own: bool,
    query_plan: Option<QueryPlan>,
    between_reads: Option<String>,
    projection: Option<String>,
    commit_fails: bool,
    rollback_fails: bool,
    mediator: Option<Opaque<Arc<Mediator>>>,
    seen: Arc<Mutex<Seen>>,
    answer: Option<String>,
    failure: Option<Failure>,
    asked: Option<String>,
}

impl Transacting {
    /// Makes the scenario's database, where it has none yet.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::create` does: where the database cannot be reached, or the template it
    /// is copied from cannot be made.
    async fn ensure(&mut self) {
        if self.database.is_some() {
            return;
        }
        let database = ScenarioDatabase::create().await;
        self.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
        self.database = Some(database);
    }

    /// The unit of work over the scenario's database.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(self.unit_of_work.as_ref().expect("There is no database."))
    }

    /// The scenario's database.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("There is no database.")
    }

    /// What the example command's handler does, as the scenario has said it so far.
    ///
    /// # Panics
    ///
    /// Where no handler is registered for the example command.
    fn actions(&mut self) -> &mut Vec<Action> {
        self.command_actions
            .as_mut()
            .expect("No handler is registered for the example command.")
    }

    /// What the example query's handler does, as the scenario has said it so far.
    ///
    /// # Panics
    ///
    /// Where no handler is registered for the example query.
    fn query_plan(&mut self) -> &mut QueryPlan {
        self.query_plan
            .as_mut()
            .expect("No handler is registered for the example query.")
    }

    /// The mediator, put together once, with everything the scenario said of it.
    ///
    /// # Panics
    ///
    /// Where there is no database yet. Never otherwise in practice: each handler is registered
    /// once, and the mediator is made known to them once.
    fn mediator(&mut self) -> Arc<Mediator> {
        if let Some(Opaque(mediator)) = &self.mediator {
            return Arc::clone(mediator);
        }
        let unit_of_work = self.unit_of_work();
        let url = self.database().url();
        let meeting = Arc::new(Barrier::new(2));
        let mediator_of = Arc::new(OnceLock::new());
        let mut mediator = Mediator::default();
        if self.commands_in_a_transaction {
            mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(&unit_of_work)));
        }
        if self.commit_fails {
            mediator.add_command_behaviour(BreaksItsConstraint {
                unit_of_work: Arc::clone(&unit_of_work),
            });
        }
        if self.rollback_fails {
            mediator.add_command_behaviour(TakesTheConnectionAway {
                unit_of_work: Arc::clone(&unit_of_work),
                database: url.clone(),
            });
        }
        if self.queries_read_only {
            mediator
                .add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(&unit_of_work)));
        }
        if let Some(actions) = self.command_actions.clone() {
            let store = self.projection.clone().map(|note| {
                Arc::new(ProjectingEventStore::new(
                    PostgresEventStore::new(Arc::clone(&unit_of_work), Examples),
                    vec![Box::new(WritesItsNote {
                        note,
                        unit_of_work: Arc::clone(&unit_of_work),
                        seen: Arc::clone(&self.seen),
                    }) as Box<dyn Projection<String>>],
                ))
            });
            mediator
                .handle_command(ExampleCommandHandler {
                    unit_of_work: Arc::clone(&unit_of_work),
                    database: url.clone(),
                    seen: Arc::clone(&self.seen),
                    answer: self
                        .command_answer
                        .clone()
                        .unwrap_or_else(|| "handled".to_owned()),
                    actions,
                    store,
                    meeting: Arc::clone(&meeting),
                    mediator: Arc::clone(&mediator_of),
                    other_runs_its_own: self.other_runs_its_own,
                })
                .expect("registered");
        }
        if self.other_command {
            mediator
                .handle_command(OtherCommandHandler {
                    seen: Arc::clone(&self.seen),
                })
                .expect("registered");
        }
        if let Some(plan) = self.query_plan.clone() {
            mediator
                .handle_query(ExampleQueryHandler {
                    unit_of_work: Arc::clone(&unit_of_work),
                    database: url,
                    seen: Arc::clone(&self.seen),
                    plan,
                    between_reads: self.between_reads.clone(),
                    meeting,
                })
                .expect("registered");
        }
        let mediator = Arc::new(mediator);
        mediator_of
            .set(Arc::downgrade(&mediator))
            .expect("set once");
        self.mediator = Some(Opaque(Arc::clone(&mediator)));
        mediator
    }

    /// The example command, as the scenario has said it runs.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment it is asked at is written as a moment is.
    fn the_example_command(&self) -> ExampleCommand {
        ExampleCommand {
            stamp: Stamp::new(asked_at(), None),
            runs_its_own: self.runs_its_own,
        }
    }

    fn settled(&mut self, outcome: Result<String, Failure>) {
        match outcome {
            Ok(answer) => self.answer = Some(answer),
            Err(failure) => self.failure = Some(failure),
        }
    }

    /// What the handlers and the projection saw.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.seen.lock().expect("what was seen")
    }

    /// The notes, in order, as a connection of their own reads them.
    ///
    /// # Panics
    ///
    /// Where there is no database yet, it cannot be reached, or it has no place to keep notes.
    async fn notes(&self) -> Vec<String> {
        sqlx::query_scalar("select note from notes order by note")
            .fetch_all(&mut self.database().connect().await)
            .await
            .expect("the notes")
    }
}

// Putting it together -------------------------------------------------------------

/// Has the mediator's commands run in a transaction, over the scenario's database.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[given(expr = "a mediator whose commands run in a transaction")]
#[given(expr = "the mediator's commands run in a transaction")]
async fn commands_in_a_transaction(world: &mut Transacting) {
    world.ensure().await;
    world.commands_in_a_transaction = true;
}

/// Has the mediator's queries run in a read-only transaction, over the scenario's database.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[given(expr = "a mediator whose queries run in a read-only transaction")]
async fn queries_read_only(world: &mut Transacting) {
    world.ensure().await;
    world.queries_read_only = true;
}

/// Makes the table the notes are kept in.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached, or it does not make the table.
#[given(expr = "a place to keep notes")]
async fn a_place_to_keep_notes(world: &mut Transacting) {
    sqlx::raw_sql("create table notes (note text not null)")
        .execute(&mut world.database().connect().await)
        .await
        .expect("the notes table");
}

// The command's handler -------------------------------------------------------------

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut Transacting) {
    world.command_actions = Some(Vec::new());
}

#[given(expr = "a handler registered for the example command that answers {string}")]
fn a_command_handler_answering(world: &mut Transacting, answer: String) {
    world.command_actions = Some(Vec::new());
    world.command_answer = Some(answer);
}

#[given(expr = "a handler registered for the example command that fails")]
fn a_failing_command_handler(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::Fail]);
}

#[given(expr = "a handler registered for the example command that writes the note {string}")]
fn a_command_handler_writing(world: &mut Transacting, note: String) {
    world.command_actions = Some(vec![Action::WriteNote(note)]);
}

#[given(expr = "a handler registered for the example command that looks for a transaction")]
fn a_command_handler_looking(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::LookForATransaction]);
}

#[given(expr = "a handler registered for the example command that sends the other command")]
fn a_command_handler_sending(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::SendTheOther]);
}

#[given(
    expr = "a handler registered for the example command that waits until both commands have a connection"
)]
fn a_command_handler_waiting(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::WaitForBoth]);
}

#[given(expr = "a handler registered for the example command that asks the example query")]
fn a_command_handler_asking(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::AskTheQuery]);
}

#[given(expr = "a handler registered for the example command that leaves its connection held")]
fn a_command_handler_leaving_its_connection_held(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::LeaveTheConnectionHeld]);
}

#[given(expr = "a handler registered for the other command")]
fn the_other_command_handler(world: &mut Transacting) {
    world.other_command = true;
}

/// Has the example command's handler fail once it has done what it was said to do so far.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler fails after writing the note")]
#[given(expr = "the handler fails once the projection has run")]
#[given(expr = "the command's handler fails once the query has answered")]
#[given(expr = "the handler fails after leaving its connection held")]
fn the_handler_fails_then(world: &mut Transacting) {
    world.actions().push(Action::Fail);
}

/// Has the example command's handler look for the note on another connection.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler looks for the note on another connection before it answers")]
fn looks_on_another_connection(world: &mut Transacting) {
    world.actions().push(Action::LookOnAnotherConnection);
}

/// Has the example command's handler append an event, which a projection writing `note` is given.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "an example projection that writes the note {string}")]
fn an_example_projection(world: &mut Transacting, note: String) {
    world.projection = Some(note);
    world.actions().push(Action::Append);
}

/// Has the example command's handler send the other command.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler sends the other command once it has written the note")]
fn sends_the_other_then(world: &mut Transacting) {
    world.actions().push(Action::SendTheOther);
}

/// Has the example command's handler ask the example query.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the command's handler asks the example query once it has written the note")]
fn asks_the_query_then(world: &mut Transacting) {
    world.actions().push(Action::AskTheQuery);
}

/// Has the example command's handler write the note `note`.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the command's handler writes the note {string} once the query has answered")]
fn writes_then(world: &mut Transacting, note: String) {
    world.actions().push(Action::WriteNote(note));
}

#[given(expr = "the example command runs its own transactions")]
fn runs_its_own(world: &mut Transacting) {
    world.runs_its_own = true;
}

#[given(expr = "the other command runs its own transactions")]
fn the_other_runs_its_own(world: &mut Transacting) {
    world.other_runs_its_own = true;
}

/// Makes a table with a constraint checked only at the commit, and has the command break it.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached, or it does not make the table.
#[given(expr = "the commit will fail")]
async fn the_commit_will_fail(world: &mut Transacting) {
    sqlx::raw_sql(
        "create table held_back (
           id int,
           constraint held_back_once unique (id) deferrable initially deferred
         )",
    )
    .execute(&mut world.database().connect().await)
    .await
    .expect("a table to break");
    world.commit_fails = true;
}

#[given(expr = "the rollback will fail")]
fn the_rollback_will_fail(world: &mut Transacting) {
    world.rollback_fails = true;
}

// The query's handler ------------------------------------------------------------------

#[given(expr = "a handler registered for the example query that answers {string}")]
fn a_query_handler_answering(world: &mut Transacting, answer: String) {
    world.query_plan = Some(QueryPlan {
        answer,
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that fails")]
fn a_failing_query_handler(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        fails: true,
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that looks for the note")]
fn a_query_handler_looking(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        looks_for_the_note: true,
        answer: "found".to_owned(),
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that reads the notes twice")]
fn a_query_handler_reading_twice(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        reads_twice: true,
        answer: "read".to_owned(),
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that writes the note {string}")]
fn a_query_handler_writing(world: &mut Transacting, note: String) {
    world.query_plan = Some(QueryPlan {
        writes: Some(note),
        ..QueryPlan::default()
    });
}

#[given(
    expr = "a handler registered for the example query that waits until both queries have a connection"
)]
fn a_query_handler_waiting(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        waits_for_both: true,
        answer: "found".to_owned(),
        ..QueryPlan::default()
    });
}

/// Has the example query's handler ask a reader.
///
/// # Panics
///
/// Where no handler is registered for the example query, as `Transacting::query_plan` says.
#[given(expr = "an example reader the handler asks")]
fn a_reader(world: &mut Transacting) {
    world.query_plan().asks_a_reader = true;
}

#[given(expr = "the note {string} is written on another connection between the two reads")]
fn written_between_the_reads(world: &mut Transacting, note: String) {
    world.between_reads = Some(note);
}

// Sending and asking -------------------------------------------------------------------

/// Sends the example command, and keeps its answer or its failure.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; or where a handler panics while
/// it is sent, as `Mediator::send` says: a lock on what was seen has been poisoned, the handler
/// appends with no projection said, or the mediator is gone before the handler sends to it.
#[when(expr = "the example command is sent")]
async fn the_example_command_is_sent(world: &mut Transacting) {
    let mediator = world.mediator();
    let outcome = mediator.send(world.the_example_command()).await;
    world.settled(outcome);
}

/// Sends two example commands at the same time.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; where a handler panics while
/// they are sent, as `Mediator::send` says; or where either of them fails.
#[when(expr = "two example commands are sent at the same time")]
async fn two_commands(world: &mut Transacting) {
    let mediator = world.mediator();
    let (first, second) = tokio::join!(
        mediator.send(world.the_example_command()),
        mediator.send(world.the_example_command())
    );
    first.expect("sent");
    second.expect("sent");
}

/// Asks the example query, and keeps its answer or its failure.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; or where the handler panics
/// while it is asked, as `Mediator::query` says: a lock on what was seen has been poisoned.
#[when(expr = "the example query is asked")]
async fn the_example_query_is_asked(world: &mut Transacting) {
    let mediator = world.mediator();
    let outcome = mediator.query(ExampleQuery).await;
    world.settled(outcome);
}

/// Asks two example queries at the same time.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; where the handler panics while
/// they are asked, as `Mediator::query` says; or where either of them fails.
#[when(expr = "two example queries are asked at the same time")]
async fn two_queries(world: &mut Transacting) {
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.query(ExampleQuery), mediator.query(ExampleQuery));
    first.expect("asked");
    second.expect("asked");
}

/// Asks the unit of work for its connection with no request underway, and keeps what it was refused
/// with.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[when(expr = "the connection is asked for")]
async fn the_connection_is_asked_for(world: &mut Transacting) {
    world.ensure().await;
    world.asked = world.unit_of_work().connection().err().map(|failure| {
        failure
            .downcast_ref::<Refused>()
            .map_or_else(|| failure.to_string(), |refused| refused.code().to_owned())
    });
}

// What came of it -------------------------------------------------------------------------

/// Checks the request was answered `answer`.
///
/// # Panics
///
/// Where it failed, or was answered something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer is {string}")]
fn the_answer_is(world: &mut Transacting, answer: String) {
    assert!(world.failure.is_none(), "It failed: {:?}", world.failure);
    assert_eq!(world.answer.as_deref(), Some(answer.as_str()));
}

/// Checks sending failed with the handler's own failure.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "sending it fails with the handler's own failure")]
fn fails_with_the_handlers_failure(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    assert!(
        failure.downcast_ref::<PlantedFailure>().is_some(),
        "It failed with {failure:?}"
    );
}

/// Checks sending failed with the constraint the commit broke.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "sending it fails with the commit's own failure")]
fn fails_with_the_commits_failure(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    let constraint = failure
        .downcast_ref::<sqlx::Error>()
        .and_then(|database| database.as_database_error())
        .and_then(|database| database.constraint().map(str::to_owned));
    assert_eq!(
        constraint.as_deref(),
        Some("held_back_once"),
        "It failed with {failure:?}"
    );
}

/// Checks sending was refused with `code`.
///
/// # Panics
///
/// Where it did not fail, or was not refused with `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "sending it is refused with {string}")]
fn sending_is_refused_with(world: &mut Transacting, code: String) {
    let failure = world.failure.as_ref().expect("It was not refused.");
    assert_eq!(
        failure.downcast_ref::<Refused>().map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

/// Checks asking failed because the transaction is read-only.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "asking fails because the transaction is read-only")]
fn read_only(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    let code = failure
        .downcast_ref::<sqlx::Error>()
        .and_then(|database| database.as_database_error())
        .and_then(|database| database.code().map(std::borrow::Cow::into_owned));
    // 25006 is read_only_sql_transaction.
    assert_eq!(code.as_deref(), Some("25006"), "It failed with {failure:?}");
}

/// Checks asking for the connection was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "asking is refused with {string}")]
fn asking_is_refused_with(world: &mut Transacting, code: String) {
    assert_eq!(world.asked.as_deref(), Some(code.as_str()));
}

/// Checks the other command's handler was not called.
///
/// # Panics
///
/// Where it was called, or a lock on what was seen has been poisoned by a panic while it was held.
#[then(expr = "the other command's handler has not been called")]
fn the_other_not_called(world: &mut Transacting) {
    assert!(!world.seen().other_called);
}

/// Checks the note `note` was kept.
///
/// # Panics
///
/// Where it was not, or the notes cannot be read, as `Transacting::notes` says.
#[then(expr = "the note {string} is there")]
async fn the_note_is_there(world: &mut Transacting, note: String) {
    let notes = world.notes().await;
    assert!(notes.contains(&note), "The notes are {notes:?}.");
}

/// Checks no note was kept.
///
/// # Panics
///
/// Where one was, or the notes cannot be read, as `Transacting::notes` says.
#[then(expr = "no notes are there")]
async fn no_notes(world: &mut Transacting) {
    assert_eq!(world.notes().await, Vec::<String>::new());
}

/// Checks the handler looked for the note on another connection and did not find it.
///
/// # Panics
///
/// Where it did not look, it found it, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler did not find the note")]
fn did_not_find(world: &mut Transacting) {
    assert_eq!(world.seen().handler_found_the_note, Some(false));
}

/// Checks the handler and the projection ran on the same connection.
///
/// # Panics
///
/// Where the projection did not run, they ran on different connections, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the handler and the projection ran on the same connection")]
fn handler_and_projection(world: &mut Transacting) {
    let seen = world.seen();
    assert!(
        seen.projection_connection.is_some(),
        "The projection did not run."
    );
    assert_eq!(
        seen.command_connections.first().copied(),
        seen.projection_connection
    );
}

/// Checks the query's handler and the reader ran on the same connection.
///
/// # Panics
///
/// Where the reader was not asked, they ran on different connections, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the handler and the reader ran on the same connection")]
fn handler_and_reader(world: &mut Transacting) {
    let seen = world.seen();
    assert!(
        seen.reader_connection.is_some(),
        "The reader was not asked."
    );
    assert_eq!(
        seen.query_connections.first().copied(),
        seen.reader_connection
    );
}

/// Checks the command and the query ran on the same connection.
///
/// # Panics
///
/// Where either did not run on a connection, they ran on different ones, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the command and the query ran on the same connection")]
fn command_and_query(world: &mut Transacting) {
    let seen = world.seen();
    assert!(!seen.command_connections.is_empty() && !seen.query_connections.is_empty());
    assert_eq!(seen.command_connections[0], seen.query_connections[0]);
}

/// Checks the two commands ran on different connections.
///
/// # Panics
///
/// Where other than two commands ran on a connection, they ran on the same one, or a lock on what
/// was seen has been poisoned by a panic while it was held.
#[then(expr = "the two commands ran on different connections")]
fn two_commands_apart(world: &mut Transacting) {
    let seen = world.seen();
    assert_eq!(seen.command_connections.len(), 2);
    assert_ne!(seen.command_connections[0], seen.command_connections[1]);
}

/// Checks the two queries ran on different connections.
///
/// # Panics
///
/// Where other than two queries ran on a connection, they ran on the same one, or a lock on what
/// was seen has been poisoned by a panic while it was held.
#[then(expr = "the two queries ran on different connections")]
fn two_queries_apart(world: &mut Transacting) {
    let seen = world.seen();
    assert_eq!(seen.query_connections.len(), 2);
    assert_ne!(seen.query_connections[0], seen.query_connections[1]);
}

/// Checks the handler looked for a transaction and found none.
///
/// # Panics
///
/// Where it did not look, it found one, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler found nothing underway")]
fn found_nothing_underway(world: &mut Transacting) {
    assert_eq!(world.seen().found_underway, Some(false));
}

/// Checks the handler looked for a transaction and found one.
///
/// # Panics
///
/// Where it did not look, it found none, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler found a transaction underway")]
fn found_underway(world: &mut Transacting) {
    assert_eq!(world.seen().found_underway, Some(true));
}

/// Checks the query looked for the note and found it.
///
/// # Panics
///
/// Where it did not look, it did not find it, or a lock on what was seen has been poisoned by a
/// panic while it was held.
#[then(expr = "the query found the note")]
fn the_query_found(world: &mut Transacting) {
    assert_eq!(world.seen().query_found_the_note, Some(true));
}

/// Checks the query's second read did not find the note `note`.
///
/// # Panics
///
/// Where the query did not read the notes a second time, it found the note, or a lock on what was
/// seen has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the query did not find the note {string}")]
fn the_query_did_not_find(world: &mut Transacting, note: String) {
    // Read twice, or the scenario says nothing: a query that never got as far as its second read
    // never found anything either.
    let second = world
        .seen()
        .second_read
        .clone()
        .expect("The query did not read the notes a second time.");
    assert!(!second.contains(&note), "It found it.");
}

// Given back once the pool has taken it back, which it does a moment after the request lets go.
/// Checks every connection has been given back to the pool.
///
/// # Panics
///
/// Where there is no database yet, or a connection is still out after two seconds.
#[then(expr = "every connection has been given back")]
async fn every_connection_given_back(world: &mut Transacting) {
    let pool = world.database().pool();
    let mut out = 0;
    for _ in 0..200 {
        out = pool.size() as usize - pool.num_idle();
        if out == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(out, 0, "{out} connection(s) never came back.");
}

// Asked from outside, as everybody else would see it.
/// Checks no connection is left in a transaction.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached or does not answer, or a connection is
/// still in a transaction after two seconds.
#[then(expr = "no connection is left in a transaction")]
async fn none_left_in_a_transaction(world: &mut Transacting) {
    let mut outside = world.database().connect().await;
    let mut left = 0;
    for _ in 0..200 {
        left = sqlx::query_scalar::<_, i64>(
            "select count(*) from pg_stat_activity
              where datname = current_database() and pid <> pg_backend_pid()
                and state like 'idle in transaction%'",
        )
        .fetch_one(&mut outside)
        .await
        .expect("the connections");
        if left == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(left, 0, "{left} connection(s) were left in a transaction.");
}
