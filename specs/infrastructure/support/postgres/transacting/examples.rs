//! The world and the steps of the transaction behaviours' features, in
//! `support/postgres/transacting.rs`: the example requests, their handlers, and the behaviours that
//! break a transaction.

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::behaviour::{About, Behaviour, Next, Outcome, Request};
use croquetscores_application::mediator::command::{Command, Stamp};
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::query::Query;
use croquetscores_application::mediator::query_handler::QueryHandler;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::unit_of_work::{AtTheEnd, UnitOfWork};
use croquetscores_infrastructure::events::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use serde_json::json;
use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use tokio::sync::Barrier;

/// The moment the scenarios' requests are asked at.
///
/// # Panics
///
/// Never in practice: the moment is written as a moment is.
pub(super) fn asked_at() -> ReadOnlyDate {
    ReadOnlyDate::from_str("2026-09-17T09:00:00.000Z").expect("a moment")
}

#[derive(Debug)]
pub(super) struct ExampleCommand {
    pub(super) stamp: Stamp,
    pub(super) runs_its_own: bool,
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
pub(super) struct OtherCommand {
    pub(super) stamp: Stamp,
    pub(super) runs_its_own: bool,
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
pub(super) struct ExampleQuery;

impl Query for ExampleQuery {
    type Answer = String;
}

/// The failure a handler is made to give, which a scenario recognises as its own.
#[derive(Debug)]
pub(super) struct PlantedFailure;

impl std::fmt::Display for PlantedFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the handler failed")
    }
}

impl std::error::Error for PlantedFailure {}

/// What the handlers and the projection saw, shared with the world.
#[derive(Debug, Default)]
pub(super) struct Seen {
    pub(super) command_connections: Vec<i32>,
    pub(super) query_connections: Vec<i32>,
    pub(super) projection_connection: Option<i32>,
    pub(super) reader_connection: Option<i32>,
    pub(super) handler_found_the_note: Option<bool>,
    pub(super) found_underway: Option<bool>,
    pub(super) query_found_the_note: Option<bool>,
    pub(super) second_read: Option<Vec<String>>,
    pub(super) other_called: bool,
}

pub(super) type Shared = Arc<Mutex<Seen>>;

/// What a command's handler does, in the order the scenario said it.
#[derive(Debug, Clone)]
pub(super) enum Action {
    WriteNote(String),
    LookOnAnotherConnection,
    LookOnItsOwnConnection,
    LeaveToTheEnd(String),
    LeaveWhatFailsToTheEnd,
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
pub(super) struct QueryPlan {
    pub(super) answer: String,
    pub(super) fails: bool,
    pub(super) looks_for_the_note: bool,
    pub(super) reads_twice: bool,
    pub(super) writes: Option<String>,
    pub(super) waits_for_both: bool,
    pub(super) asks_a_reader: bool,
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
pub(super) struct Examples;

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
pub(super) struct WritesItsNote {
    pub(super) note: String,
    pub(super) unit_of_work: Arc<UnitOfWork>,
    pub(super) seen: Shared,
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

/// Writes the notes left to the end of a command as one note, so that a scenario can tell them done
/// together from done one after another.
struct WritesWhatWasLeft {
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl AtTheEnd for WritesWhatWasLeft {
    /// Writes `left` as one note.
    async fn carry_out(&self, left: BTreeSet<String>) -> Result<(), Failure> {
        let notes: Vec<String> = left.into_iter().collect();
        write_note(&self.unit_of_work, &notes.join(" and ")).await
    }
}

/// Fails at the end of a command.
struct FailsAtTheEnd;

#[async_trait]
impl AtTheEnd for FailsAtTheEnd {
    /// Fails, whatever was left.
    async fn carry_out(&self, _left: BTreeSet<String>) -> Result<(), Failure> {
        Err(Box::new(PlantedFailure))
    }
}

pub(super) type Store = ProjectingEventStore<PostgresEventStore<Examples>>;

pub(super) struct ExampleCommandHandler {
    pub(super) unit_of_work: Arc<UnitOfWork>,
    pub(super) database: String,
    pub(super) seen: Shared,
    pub(super) answer: String,
    pub(super) actions: Vec<Action>,
    pub(super) store: Option<Arc<Store>>,
    pub(super) meeting: Arc<Barrier>,
    pub(super) mediator: Arc<OnceLock<Weak<Mediator>>>,
    pub(super) other_runs_its_own: bool,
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
        // One for the whole command, as what leaves work to the end is one thing however often it does.
        let at_the_end: Arc<dyn AtTheEnd> = Arc::new(WritesWhatWasLeft {
            unit_of_work: Arc::clone(&self.unit_of_work),
        });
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
                Action::LookOnItsOwnConnection => {
                    let notes = read_notes(&self.unit_of_work).await?;
                    self.seen
                        .lock()
                        .expect("what was seen")
                        .handler_found_the_note = Some(!notes.is_empty());
                }
                Action::LeaveToTheEnd(note) => {
                    self.unit_of_work
                        .leave_to_the_end(&at_the_end, [note.clone()])?;
                }
                Action::LeaveWhatFailsToTheEnd => {
                    let fails: Arc<dyn AtTheEnd> = Arc::new(FailsAtTheEnd);
                    self.unit_of_work.leave_to_the_end(&fails, [])?;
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

pub(super) struct OtherCommandHandler {
    pub(super) seen: Shared,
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

pub(super) struct ExampleQueryHandler {
    pub(super) unit_of_work: Arc<UnitOfWork>,
    pub(super) database: String,
    pub(super) seen: Shared,
    pub(super) plan: QueryPlan,
    pub(super) between_reads: Option<String>,
    pub(super) meeting: Arc<Barrier>,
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
pub(super) struct BreaksItsConstraint {
    pub(super) unit_of_work: Arc<UnitOfWork>,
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
pub(super) struct TakesTheConnectionAway {
    pub(super) unit_of_work: Arc<UnitOfWork>,
    pub(super) database: String,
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
