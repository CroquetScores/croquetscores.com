//! The steps of `server.feature`, carried out against the application as the composition root
//! builds it (`rust/crates/web/src/server.rs`), over Postgres. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The example requests and the example range are the application's own examples, so that "the
//! example command" means here what it means in the mediator's features. The handlers are this
//! feature's, since what they do, write a note, needs the application's unit of work.
#![warn(clippy::pedantic)]
#[path = "support/application.rs"]
mod application;
// The files of the steps beneath are included under names those steps never use themselves,
// since the check that nothing beneath names the web tier (layers.feature) counts every module a
// runner of the web tier's has as the web tier's, wherever its file is, and the steps beneath say
// `crate::database` and `crate::examples` of their own.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
// The server's clock, which the application's harness gives the application, under the name the
// harness knows it by. Nothing in this feature sets it.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use application::Built;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{Method, Request, StatusCode};
use axum::routing::{get, post};
use croquetscores_application::command_handler::CommandHandler;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::projection::Projection;
use croquetscores_application::query_handler::QueryHandler;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use example_requests::{
    ExampleCommand, ExampleCommandValidator, ExampleQuery, ExampleQueryValidator, ExampleRange,
    PlantedFailure, code_of,
};

/// What a handler the scenario registers does, in the order it does it: writes its note, if it has
/// one, then fails or answers.
#[derive(Debug, Clone, Default)]
struct Plan {
    answer: String,
    note: Option<String>,
    fails: bool,
}

async fn write_note(unit_of_work: &UnitOfWork, note: &str) -> Result<(), Failure> {
    let mut connection = unit_of_work.connection()?;
    sqlx::query("insert into notes (note) values ($1)")
        .bind(note)
        .execute(connection.get())
        .await?;
    Ok(())
}

/// A handler, of the example command or the example query, that asks for its connection rather
/// than being handed one, as every real handler does: so what it writes is in whatever transaction
/// the application gave the request.
struct Planned<R> {
    plan: Plan,
    unit_of_work: Arc<UnitOfWork>,
    request: std::marker::PhantomData<fn() -> R>,
}

impl<R> Planned<R> {
    async fn carried_out(&self) -> Result<String, Failure> {
        if let Some(note) = &self.plan.note {
            write_note(&self.unit_of_work, note).await?;
        }
        if self.plan.fails {
            return Err(Box::new(PlantedFailure("the handler failed".to_owned())));
        }
        Ok(self.plan.answer.clone())
    }
}

#[async_trait]
impl CommandHandler for Planned<ExampleCommand> {
    type Command = ExampleCommand;

    async fn handle(&self, _command: &ExampleCommand) -> Result<String, Failure> {
        self.carried_out().await
    }
}

#[async_trait]
impl QueryHandler for Planned<ExampleQuery> {
    type Query = ExampleQuery;

    async fn handle(&self, _query: &ExampleQuery) -> Result<String, Failure> {
        self.carried_out().await
    }
}

/// A projection that keeps what it was given.
struct Keeping(Arc<Mutex<Vec<String>>>);

#[async_trait]
impl Projection<String> for Keeping {
    /// Keeps the events it is given, after those it was given before.
    ///
    /// # Panics
    ///
    /// Where a step panicked while it held what the projection was given.
    async fn project(&self, _stream: &str, _first: u64, events: &[String]) -> Result<(), Failure> {
        self.0
            .lock()
            .expect("what the projection was given")
            .extend(events.iter().cloned());
        Ok(())
    }
}

/// A projection that writes its note, on the connection the append is running on.
struct WritesItsNote {
    note: String,
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Projection<String> for WritesItsNote {
    async fn project(&self, _stream: &str, _first: u64, _events: &[String]) -> Result<(), Failure> {
        write_note(&self.unit_of_work, &self.note).await
    }
}

/// What the example route answers with: what the mediator answered, or the failure written out.
fn answered(outcome: Result<String, Failure>) -> (StatusCode, String) {
    match outcome {
        Ok(answer) => (StatusCode::OK, answer),
        Err(failure) => (StatusCode::INTERNAL_SERVER_ERROR, failure.to_string()),
    }
}

/// The application a scenario builds, what it has said of the handlers, and what came of them.
#[derive(Debug, Default, World)]
struct Server {
    built: Option<Built>,
    // What the scenario has said of the handlers, until the site is served.
    command_plan: Option<Plan>,
    query_plan: Option<Plan>,
    range: Option<ExampleRange>,
    route: Option<(Method, &'static str)>,
    stream: Option<String>,
    events: Vec<String>,
    given_to_the_projection: Arc<Mutex<Vec<String>>>,
    // What came of it.
    answer: Option<String>,
    failure: Option<Failure>,
    read_back: Option<Vec<String>>,
    response: Option<(StatusCode, String)>,
}

impl Server {
    /// The application the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has built no application.
    fn built(&mut self) -> &mut Built {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    /// The application's unit of work, which a request's transaction is opened in.
    ///
    /// # Panics
    ///
    /// As `built` does: where the scenario has built no application.
    fn unit_of_work(&mut self) -> Arc<UnitOfWork> {
        Arc::clone(&self.built().application().unit_of_work)
    }

    /// The mediator as the routes have it, with the handlers the scenario said registered first.
    ///
    /// # Panics
    ///
    /// Where the scenario has built no application, or says a handler once the mediator has been
    /// asked for, when nothing more can be registered with it.
    fn mediator(&mut self) -> Arc<Mediator> {
        let unit_of_work = self.unit_of_work();
        if let Some(plan) = self.command_plan.take() {
            self.built()
                .registering()
                .handle_command(Planned::<ExampleCommand> {
                    plan,
                    unit_of_work: Arc::clone(&unit_of_work),
                    request: std::marker::PhantomData,
                })
                .expect("registered");
        }
        if let Some(plan) = self.query_plan.take() {
            self.built()
                .registering()
                .handle_query(Planned::<ExampleQuery> {
                    plan,
                    unit_of_work,
                    request: std::marker::PhantomData,
                })
                .expect("registered");
        }
        self.built().mediator()
    }

    /// What the handler of the example command is to do.
    ///
    /// # Panics
    ///
    /// Where the scenario has registered no handler for the example command.
    fn command_plan(&mut self) -> &mut Plan {
        self.command_plan
            .as_mut()
            .expect("No handler is registered for the example command.")
    }

    /// The example range the scenario gave.
    ///
    /// # Panics
    ///
    /// Where the scenario has given no example range.
    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    fn settled<T>(&mut self, outcome: Result<T, Failure>) -> Option<T> {
        match outcome {
            Ok(answer) => Some(answer),
            Err(failure) => {
                self.failure = Some(failure);
                None
            }
        }
    }

    /// The stream the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no stream.
    fn stream(&self) -> String {
        self.stream.clone().expect("No stream has been named.")
    }

    /// The notes written, in order.
    ///
    /// # Panics
    ///
    /// Where the scenario has built no application, or has made no place to keep notes, or the
    /// scenario's database cannot be reached, as `ScenarioDatabase::connect` says.
    async fn notes(&mut self) -> Vec<String> {
        let mut connection = self.built().database().connect().await;
        sqlx::query_scalar("select note from notes order by note")
            .fetch_all(&mut connection)
            .await
            .expect("the notes")
    }

    /// Checks that nothing the scenario sent, asked or appended failed.
    ///
    /// # Panics
    ///
    /// Where something the scenario sent, asked or appended failed.
    fn no_failure(&self) {
        assert!(self.failure.is_none(), "It failed: {:?}", self.failure);
    }
}

// Building it ----------------------------------------------------------------------------------

/// Builds the application over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or the
/// application cannot be built over it.
#[given(expr = "the application is built")]
async fn the_application_is_built(world: &mut Server) {
    world.built = Some(Built::stand_up().await);
}

/// Makes the table the handlers and projections write their notes to.
///
/// # Panics
///
/// Where the scenario has built no application, the scenario's database cannot be reached, as
/// `ScenarioDatabase::connect` says, or the table cannot be made there.
#[given(expr = "a place to keep notes")]
async fn a_place_to_keep_notes(world: &mut Server) {
    let mut connection = world.built().database().connect().await;
    sqlx::raw_sql("create table notes (note text not null)")
        .execute(&mut connection)
        .await
        .expect("the notes table");
}

// Handlers and validators ------------------------------------------------------------------------

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut Server) {
    world.command_plan = Some(Plan::default());
}

#[given(expr = "a handler registered for the example command that answers {string}")]
fn a_command_handler_answering(world: &mut Server, answer: String) {
    world.command_plan = Some(Plan {
        answer,
        ..Plan::default()
    });
}

#[given(expr = "a handler registered for the example command that writes the note {string}")]
fn a_command_handler_writing(world: &mut Server, note: String) {
    world.command_plan = Some(Plan {
        note: Some(note),
        ..Plan::default()
    });
}

/// Has the example command's handler fail once it has written its note.
///
/// # Panics
///
/// As `Server::command_plan` does: where the scenario has registered no handler for the example
/// command.
#[given(expr = "the handler fails after writing the note")]
fn the_handler_fails_after_writing(world: &mut Server) {
    world.command_plan().fails = true;
}

#[given(expr = "a handler registered for the example query")]
fn a_query_handler(world: &mut Server) {
    world.query_plan = Some(Plan::default());
}

#[given(expr = "a handler registered for the example query that answers {string}")]
fn a_query_handler_answering(world: &mut Server, answer: String) {
    world.query_plan = Some(Plan {
        answer,
        ..Plan::default()
    });
}

#[given(expr = "a handler registered for the example query that writes the note {string}")]
fn a_query_handler_writing(world: &mut Server, note: String) {
    world.query_plan = Some(Plan {
        note: Some(note),
        ..Plan::default()
    });
}

// Registered with the application's validation, which is the one in front of both lines.
/// Registers the example command's validator with the application.
///
/// # Panics
///
/// Where the scenario has built no application, or the example command already has a validator,
/// or a validator has panicked before, as `ValidationBehaviour::register_command` says.
#[given(expr = "a validator registered for the example command")]
fn a_command_validator(world: &mut Server) {
    world
        .built()
        .application()
        .validation
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

/// Registers the example query's validator with the application.
///
/// # Panics
///
/// Where the scenario has built no application, or the example query already has a validator, or a
/// validator has panicked before, as `ValidationBehaviour::register_query` says.
#[given(expr = "a validator registered for the example query")]
fn a_query_validator(world: &mut Server) {
    world
        .built()
        .application()
        .validation
        .register_query(ExampleQueryValidator)
        .expect("registered");
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut Server) {
    world.range = Some(ExampleRange::default());
}

/// Has the example range start at `start`.
///
/// # Panics
///
/// As `Server::range` does: where the scenario has given no example range.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Server, start: i64) {
    world.range().start = Some(start);
}

// Sending and asking -------------------------------------------------------------------------------

/// Sends the example command, over the default range, to the mediator the routes have.
///
/// # Panics
///
/// As `Server::mediator` and `Mediator::send` do: where the scenario has built no application, says
/// a handler once the mediator has been asked for, or a handler or validator panics.
#[when(expr = "the example command is sent")]
async fn the_example_command_is_sent(world: &mut Server) {
    let outcome = world
        .mediator()
        .send(ExampleCommand::asked_for(ExampleRange::default()))
        .await;
    world.answer = world.settled(outcome);
}

/// Sends the example command, over the example range, to the mediator the routes have.
///
/// # Panics
///
/// Where the scenario has given no example range, or as `Server::mediator` and `Mediator::send` do:
/// where the scenario has built no application, says a handler once the mediator has been asked
/// for, or a handler or validator panics.
#[when(expr = "the example command is sent for the example range")]
async fn the_example_command_is_sent_for_the_range(world: &mut Server) {
    let range = *world.range();
    let outcome = world
        .mediator()
        .send(ExampleCommand::asked_for(range))
        .await;
    world.answer = world.settled(outcome);
}

/// Asks the example query, over the default range, of the mediator the routes have.
///
/// # Panics
///
/// As `Server::mediator` and `Mediator::query` do: where the scenario has built no application,
/// says a handler once the mediator has been asked for, or a handler or validator panics.
#[when(expr = "the example query is asked")]
async fn the_example_query_is_asked(world: &mut Server) {
    let outcome = world
        .mediator()
        .query(ExampleQuery {
            range: ExampleRange::default(),
        })
        .await;
    world.answer = world.settled(outcome);
}

/// Asks the example query, over the example range, of the mediator the routes have.
///
/// # Panics
///
/// Where the scenario has given no example range, or as `Server::mediator` and `Mediator::query`
/// do: where the scenario has built no application, says a handler once the mediator has been
/// asked for, or a handler or validator panics.
#[when(expr = "the example query is asked for the example range")]
async fn the_example_query_is_asked_for_the_range(world: &mut Server) {
    let range = *world.range();
    let outcome = world.mediator().query(ExampleQuery { range }).await;
    world.answer = world.settled(outcome);
}

// The routes -----------------------------------------------------------------------------------------

// The example routes reach the mediator the way any route does, as the state of the router they
// were mounted on, rather than being handed the application's. A command they send says when it
// was asked for with a fixed moment, since what says when a request arrived comes with its own
// feature (requested_at).
/// Mounts a route at `/example` that sends the example command when it is posted to.
///
/// # Panics
///
/// Where the scenario has built no application.
#[given(expr = "an example route that sends the example command")]
fn a_route_that_sends(world: &mut Server) {
    world.built().mount(Router::new().route(
        "/example",
        post(|State(mediator): State<Arc<Mediator>>| async move {
            answered(
                mediator
                    .send(ExampleCommand::asked_for(ExampleRange::default()))
                    .await,
            )
        }),
    ));
    world.route = Some((Method::POST, "/example"));
}

/// Mounts a route at `/example` that asks the example query when it is asked for.
///
/// # Panics
///
/// Where the scenario has built no application.
#[given(expr = "an example route that asks the example query")]
fn a_route_that_asks(world: &mut Server) {
    world.built().mount(Router::new().route(
        "/example",
        get(|State(mediator): State<Arc<Mediator>>| async move {
            answered(
                mediator
                    .query(ExampleQuery {
                        range: ExampleRange::default(),
                    })
                    .await,
            )
        }),
    ));
    world.route = Some((Method::GET, "/example"));
}

/// Asks the site for the example route, as a reader would, and keeps what it answered.
///
/// # Panics
///
/// Where the scenario has mounted no example route or built no application, says a handler once
/// the mediator has been asked for, the site's own files cannot be read, or what the route answered
/// is not text.
#[when(expr = "the example route is requested")]
async fn the_example_route_is_requested(world: &mut Server) {
    let (method, address) = world.route.clone().expect("There is no example route.");
    // Registered before the site is asked, as the composition root registers them.
    world.mediator();
    let request = Request::builder()
        .method(method)
        .uri(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    let response = world.built().ask(request).await;
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body");
    world.response = Some((
        status,
        String::from_utf8(body.to_vec()).expect("the body is text"),
    ));
}

// The events -----------------------------------------------------------------------------------------

#[given(expr = "a stream nobody has written to")]
fn a_stream_nobody_has_written_to(world: &mut Server) {
    // The scenario's database is its own and starts with no events, so any name is one nobody has
    // written to.
    world.stream = Some("example/stream".to_owned());
}

#[given(expr = "an event called {string}")]
fn an_event_called(world: &mut Server, called: String) {
    world.events.push(called);
}

/// Adds a projection that keeps the events it is given.
///
/// # Panics
///
/// Where the scenario has built no application.
#[given(expr = "an example projection")]
fn an_example_projection(world: &mut Server) {
    let given = Arc::clone(&world.given_to_the_projection);
    world.built().project_with(|_| Keeping(given));
}

/// Adds a projection that writes `note` on the connection the append is running on.
///
/// # Panics
///
/// Where the scenario has built no application.
#[given(expr = "a projection that writes the note {string}")]
fn a_projection_that_writes(world: &mut Server, note: String) {
    world
        .built()
        .project_with(|unit_of_work| WritesItsNote { note, unit_of_work });
}

// Appended as a request would append them, in a transaction of the application's unit of work,
// since the store refuses to do anything where no request is being served.
/// Appends the events the scenario said to its stream, expecting the stream to be at `version`.
///
/// # Panics
///
/// Where the scenario has built no application or named no stream.
#[when(expr = "the events are appended expecting version {int}")]
async fn the_events_are_appended(world: &mut Server, version: u64) {
    let unit_of_work = world.unit_of_work();
    let store = Arc::clone(&world.built().application().event_store);
    let (stream, events) = (world.stream(), world.events.clone());
    let outcome = unit_of_work
        .in_transaction(|| store.append_events(&stream, version, &events))
        .await;
    world.settled(outcome);
}

/// Reads the scenario's stream back in a read-only transaction.
///
/// # Panics
///
/// Where the scenario has built no application or named no stream.
#[when(expr = "the stream is read back")]
async fn the_stream_is_read_back(world: &mut Server) {
    let unit_of_work = world.unit_of_work();
    let store = Arc::clone(&world.built().application().event_store);
    let stream = world.stream();
    let outcome = unit_of_work
        .in_read_only_transaction(|| store.events(&stream))
        .await;
    world.read_back = world.settled(outcome);
}

// What came of it ----------------------------------------------------------------------------------

/// Checks that `note` was written, and that nothing failed.
///
/// # Panics
///
/// Where something the scenario sent, asked or appended failed, or `note` is not among the notes,
/// or as `Server::notes` does: where the scenario has built no application, has made no place to
/// keep notes, or its database cannot be reached.
#[then(expr = "the note {string} is there")]
async fn the_note_is_there(world: &mut Server, note: String) {
    world.no_failure();
    let notes = world.notes().await;
    assert!(notes.contains(&note), "The notes are {notes:?}.");
}

/// Checks that no note was written.
///
/// # Panics
///
/// Where a note was written, or as `Server::notes` does: where the scenario has built no
/// application, has made no place to keep notes, or its database cannot be reached.
#[then(expr = "no notes are there")]
async fn no_notes_are_there(world: &mut Server) {
    assert_eq!(world.notes().await, Vec::<String>::new());
}

/// Checks that what the scenario sent or asked was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with another code.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Server, code: String) {
    let failure = world.failure.as_ref().expect("It was not refused.");
    assert_eq!(
        code_of(failure),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

// The pool is made empty and opens a connection only when one is asked for, so one it has never
// opened is one nothing took.
/// Checks that the application's pool has opened no connection.
///
/// # Panics
///
/// Where the scenario has built no application, or a connection was taken.
#[then(expr = "no connection was taken for it")]
fn no_connection_was_taken(world: &mut Server) {
    let taken = world.built().application().pool.size();
    assert_eq!(
        taken, 0,
        "The request took {taken} connection(s) before it was refused."
    );
}

/// Checks that what was sent or asked answered `answer`, and did not fail.
///
/// # Panics
///
/// Where what was sent or asked failed, or answered something other than `answer`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer is {string}")]
fn the_answer_is(world: &mut Server, answer: String) {
    world.no_failure();
    assert_eq!(world.answer.as_deref(), Some(answer.as_str()));
}

/// Checks that asking failed because the database refused to write in a read-only transaction.
///
/// # Panics
///
/// Where asking did not fail, or failed for any other reason.
#[then(expr = "asking fails because the transaction is read-only")]
fn asking_fails_read_only(world: &mut Server) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    let code = failure
        .downcast_ref::<sqlx::Error>()
        .and_then(|database| database.as_database_error())
        .and_then(|database| database.code().map(Cow::into_owned));
    // 25006 is read_only_sql_transaction.
    assert_eq!(code.as_deref(), Some("25006"), "It failed with {failure:?}");
}

/// Checks that the example route answered `answer`, and answered it as a success.
///
/// # Panics
///
/// Where the scenario has not requested the example route, or the route answered with a status
/// other than success, or with something other than `answer`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the route answers {string}")]
fn the_route_answers(world: &mut Server, answer: String) {
    let (status, body) = world
        .response
        .clone()
        .expect("The example route was not requested.");
    assert_eq!(
        status,
        StatusCode::OK,
        "The route answered {status}: {body}"
    );
    assert_eq!(body, answer);
}

/// Checks that the first event read back from the stream is the one called `called`.
///
/// # Panics
///
/// Where something the scenario sent, asked or appended failed, the stream was not read back, or
/// its first event is not the one called `called`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first event is {string}")]
fn the_first_event_is(world: &mut Server, called: String) {
    world.no_failure();
    let read = world.read_back.as_ref().expect("Nothing was read back.");
    assert_eq!(read.first(), Some(&called), "The stream holds {read:?}.");
}

/// Checks that the first event the example projection was given is the one called `called`.
///
/// # Panics
///
/// Where something the scenario sent, asked or appended failed, or the first event the projection
/// was given is not the one called `called`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first event the projection was given is {string}")]
fn the_first_event_the_projection_was_given(world: &mut Server, called: String) {
    world.no_failure();
    let given = world
        .given_to_the_projection
        .lock()
        .expect("what the projection was given")
        .clone();
    assert_eq!(
        given.first(),
        Some(&called),
        "The projection was given {given:?}."
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Server::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(built) = world.and_then(|world| world.built.take()) {
                    built.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/server.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
