//! The steps of `requested_at.feature`, carried out against the application as the composition
//! root builds it (`rust/crates/web/src/server.rs`), over Postgres, with the server's clock set as
//! each scenario says. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
//!
//! The example command is the application's own example, so that "the example command" means here
//! what it means in the mediator's features. Its handler is this feature's, since what it keeps is
//! when each command it was given was asked for.
//! Not everything the harness offers is asked for here: no projection, and no database read back.
#![warn(clippy::pedantic)]
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// The files of the steps beneath are included under names those steps never use themselves, as
// server.steps.rs says, since the check that nothing beneath names the web tier (layers.feature)
// counts every module a runner of the web tier's has as the web tier's, wherever its file is.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "support/clock.rs"]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;

use std::sync::{Arc, Mutex};

use application::Built;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use croquetscores_application::command::{Command, Stamp};
use croquetscores_application::command_handler::CommandHandler;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_web::requested_at::RequestedAt;
use cucumber::{World, given, then, when};
use example_requests::{ExampleCommand, ExampleRange};
use jiff::SignedDuration;
use scenario_clock::ScenarioClock;

/// The handler of the example command. It keeps when each command it was given was asked for, as
/// it was given them: what the route sent, rather than what the route meant to.
struct Keeping {
    asked_for: Arc<Mutex<Vec<ReadOnlyDate>>>,
    /// The server's clock, when the scenario has it moved on as the command is handled.
    moves_on: Option<ScenarioClock>,
}

#[async_trait]
impl CommandHandler for Keeping {
    type Command = ExampleCommand;

    /// Keeps when `command` was asked for, and moves the server's clock on a minute where the
    /// scenario said to.
    ///
    /// # Panics
    ///
    /// Where a lock on what the handler was given has been poisoned by a panic while it was held,
    /// or where the server's clock cannot be moved on a minute, as `ScenarioClock::move_on` says.
    async fn handle(&self, command: &ExampleCommand) -> Result<String, Failure> {
        self.asked_for
            .lock()
            .expect("what the handler was given")
            .push(command.stamp().requested_at());
        // Moved from inside the handler, so that it moves while the request is being served: after
        // the request arrived, and before anything else it sends.
        if let Some(clock) = &self.moves_on {
            clock.move_on(SignedDuration::from_mins(1));
        }
        Ok(String::new())
    }
}

/// The example command, asked for when the request it came with arrived.
fn sent_with(arrived: RequestedAt) -> ExampleCommand {
    ExampleCommand::new(Stamp::new(arrived.moment(), None), ExampleRange::default())
}

/// Sends the example command `times` times, one after the other, and answers once every one of
/// them has been handled, or with the failure of the first that was not. Each takes the moment the
/// request arrived from the request afresh, as two routes the one request passed through would,
/// rather than once for all of them: so what holds them to one moment is the stamp the request
/// carries, and not these steps keeping one copy of it.
///
/// # Panics
///
/// As the example command's handler does: where a lock on what it was given has been poisoned, or
/// where the server's clock cannot be moved on a minute.
async fn sends_the_example_command(
    mediator: &Mediator,
    request: &mut Parts,
    times: usize,
) -> (StatusCode, String) {
    for _ in 0..times {
        let arrived = match RequestedAt::from_request_parts(request, &()).await {
            Ok(arrived) => arrived,
            Err(refused) => return (refused.status(), "The request was not stamped.".to_owned()),
        };
        if let Err(failure) = mediator.send(sent_with(arrived)).await {
            return (StatusCode::INTERNAL_SERVER_ERROR, failure.to_string());
        }
    }
    (StatusCode::OK, String::new())
}

/// The application the scenario built, the example route mounted on it, and when the commands it
/// sent were asked for.
#[derive(Debug, Default, World)]
struct Stamping {
    built: Option<Built>,
    /// Whether a handler is to be registered for the example command, until the site is served.
    handler: bool,
    moves_on: bool,
    asked_for: Arc<Mutex<Vec<ReadOnlyDate>>>,
    route: Option<&'static str>,
    /// What the example route answered each time it was requested, which a scenario asserts
    /// nothing of but which says why, when a command was never handled.
    answered: Vec<String>,
}

impl Stamping {
    /// The application the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn built(&mut self) -> &mut Built {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    /// The mediator as the routes have it, with the handler the scenario said registered first.
    ///
    /// # Panics
    ///
    /// Where a handler is to be registered and the application was not built or has already been
    /// served, or where the example command already has a handler.
    fn register(&mut self) {
        if !std::mem::take(&mut self.handler) {
            return;
        }
        let moves_on = self.moves_on.then(|| self.built().clock().clone());
        let asked_for = Arc::clone(&self.asked_for);
        self.built()
            .registering()
            .handle_command(Keeping {
                asked_for,
                moves_on,
            })
            .expect("registered");
    }

    /// When each example command the handler was given was asked for, in the order it was given
    /// them.
    ///
    /// # Panics
    ///
    /// Where a lock on what the handler was given has been poisoned by a panic while it was held.
    fn asked_for(&self) -> Vec<String> {
        self.asked_for
            .lock()
            .expect("what the handler was given")
            .iter()
            .map(|moment| moment.to_iso_string())
            .collect()
    }

    /// Mounts the example route, which sends the example command `times` times.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or an example route was mounted already.
    fn mount_sending(&mut self, times: usize) {
        self.built().mount(
            Router::new().route(
                "/example",
                post(
                    move |State(mediator): State<Arc<Mediator>>,
                          request: axum::extract::Request| async move {
                        let (mut parts, _) = request.into_parts();
                        sends_the_example_command(&mediator, &mut parts, times).await
                    },
                ),
            ),
        );
        self.route = Some("/example");
    }
}

// Building it ----------------------------------------------------------------------------------

/// Builds the application, over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the scenario's settings are refused, or the
/// application cannot be built from them.
#[given(expr = "the application is built")]
async fn the_application_is_built(world: &mut Stamping) {
    world.built = Some(Built::stand_up().await);
}

/// Puts the server's clock in the time zone `zone`.
///
/// # Panics
///
/// Where the scenario has not built the application, or the zone database has no zone named `zone`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the server is in the time zone {string}")]
fn the_server_is_in(world: &mut Stamping, zone: String) {
    world.built().clock().is_in(&zone);
}

/// Sets the server's clock to read `moment`.
///
/// # Panics
///
/// Where the scenario has not built the application, or `moment` is not written as an instant is.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the server's clock reads {string}")]
fn the_servers_clock_reads(world: &mut Stamping, moment: String) {
    world.built().clock().reads(&moment);
}

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut Stamping) {
    world.handler = true;
}

#[given(expr = "the server's clock moves on a minute whenever the example command is handled")]
fn the_clock_moves_on_when_handled(world: &mut Stamping) {
    world.moves_on = true;
}

// The routes -----------------------------------------------------------------------------------------

// The example routes reach the mediator the way any route does, as the state of the router they
// were mounted on, and take the moment the request arrived the way any route does too.
/// Mounts an example route that sends the example command once.
///
/// # Panics
///
/// As `mount_sending` does: where the scenario has not built the application, or an example route
/// was mounted already.
#[given(expr = "an example route that sends the example command")]
fn a_route_that_sends(world: &mut Stamping) {
    world.mount_sending(1);
}

/// Mounts an example route that sends the example command twice.
///
/// # Panics
///
/// As `mount_sending` does: where the scenario has not built the application, or an example route
/// was mounted already.
#[given(expr = "an example route that sends the example command twice")]
fn a_route_that_sends_twice(world: &mut Stamping) {
    world.mount_sending(2);
}

/// Requests the example route, having registered the handler where the scenario said to, and keeps
/// what it answered.
///
/// # Panics
///
/// Where there is no example route; where a handler is to be registered and cannot be, as
/// `register` says; or where the answer's body cannot be read.
#[given(expr = "the example route is requested")]
#[when(expr = "the example route is requested")]
async fn the_example_route_is_requested(world: &mut Stamping) {
    let address = world.route.expect("There is no example route.");
    // Registered before the site is asked, as the composition root registers them.
    world.register();
    let request = Request::builder()
        .method("POST")
        .uri(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    let response = world.built().ask(request).await;
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body");
    world
        .answered
        .push(format!("{status}: {}", String::from_utf8_lossy(&body)));
}

// What came of it ----------------------------------------------------------------------------------

/// Checks the example command was handled once, and was asked for at `moment`.
///
/// # Panics
///
/// Where the example command was handled other than once, or was asked for at another moment.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the example command was asked for at {string}")]
fn the_example_command_was_asked_for_at(world: &mut Stamping, moment: String) {
    let handled = world.asked_for();
    assert_eq!(
        handled.len(),
        1,
        "The example command was handled {} times. The example route answered {:?}.",
        handled.len(),
        world.answered
    );
    assert_eq!(handled[0], moment);
}

/// Checks the first or second example command handled was asked for at `moment`.
///
/// # Panics
///
/// Where that example command was never handled, or was asked for at another moment.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) example command was asked for at "([^"]*)"$"#)]
fn that_example_command_was_asked_for_at(world: &mut Stamping, which: String, moment: String) {
    let handled = world.asked_for();
    let at = usize::from(which == "second");
    let asked = handled.get(at).unwrap_or_else(|| {
        panic!(
            "That example command was never handled. The example route answered {:?}.",
            world.answered
        )
    });
    assert_eq!(asked, &moment);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Stamping::cucumber()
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
            "/../../../specs/rust/web-units/requested_at.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
