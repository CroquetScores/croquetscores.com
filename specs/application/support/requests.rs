//! The world and the steps that the features of what a request passes through share: the mediator,
//! the behaviours and validators it is put together with, the example requests handed in, and what
//! came of handing them in. One definition of each step, since the features are all written in
//! the same words about the same example requests, and a step defined twice in one run is
//! ambiguous. Included by the steps of each of those features.
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::behaviour::{About, Behaviour, Next, Outcome, Request};
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::validation_behaviour::{ValidationBehaviour, broken_by};
use cucumber::{World, given, then, when};
use futures::FutureExt;

use crate::examples::{
    ExampleCommand, ExampleCommandValidator, ExampleHandler, ExampleQuery, ExampleQueryValidator,
    ExampleRange, OtherCommand, OtherQuery, PanickingCommandValidator, PlantedFailure, SharedTrace,
    code_of,
};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::refused::Refused;

/// A behaviour that records passing a request in, the answer back out, and a failure back out.
struct Recording {
    name: String,
    trace: SharedTrace,
}

impl Recording {
    /// Records that the behaviour did `what`, under its name.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    fn say(&self, what: &str) {
        self.trace
            .lock()
            .expect("the trace")
            .happened
            .push(format!("{}, {what}", self.name));
    }
}

#[async_trait]
impl Behaviour for Recording {
    /// Records the request going in, and the answer or the failure coming out.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    async fn invoke<'a>(&self, _request: &'a Request, _about: About, next: Next<'a>) -> Outcome {
        self.say("going in");
        let outcome = next().await;
        self.say(if outcome.is_ok() {
            "coming out"
        } else {
            "saw the failure"
        });
        outcome
    }
}

/// A behaviour that answers without going any further.
struct Answering(String);

#[async_trait]
impl Behaviour for Answering {
    async fn invoke<'a>(&self, _request: &'a Request, _about: About, _next: Next<'a>) -> Outcome {
        Ok(Box::new(self.0.clone()))
    }
}

/// A handler, or a validator, a scenario has made and not yet registered.
#[derive(Debug)]
enum Pending {
    CommandHandler(ExampleHandler<ExampleCommand>),
    QueryHandler(ExampleHandler<ExampleQuery>),
    CommandValidator,
    QueryValidator,
}

/// What a request passes through, what was handed in, and what came of it.
#[derive(Debug, Default, World)]
pub struct Requests {
    mediator: Mediator,
    trace: SharedTrace,
    validation: Option<ValidationBehaviour>,
    pending: Option<Pending>,
    range: Option<ExampleRange>,
    answer: Option<String>,
    failure: Option<Failure>,
    broken: Vec<BrokenRule>,
    rules_checked: usize,
    fields_named: usize,
    happened_checked: usize,
    panicked: bool,
}

impl Requests {
    fn example_command_handler(&self, answer: &str) -> ExampleHandler<ExampleCommand> {
        ExampleHandler::new("example command", answer, &self.trace)
    }

    fn example_query_handler(&self, answer: &str) -> ExampleHandler<ExampleQuery> {
        ExampleHandler::new("example query", answer, &self.trace)
    }

    /// The example range the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no example range has been given.
    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    fn refused(&mut self, result: Result<(), Refused>) {
        if let Err(refusal) = result {
            self.failure = Some(Box::new(refusal));
        }
    }

    /// What came of handing a request in: the answer, or the failure. A refusal for breaking rules
    /// says which, and the steps that read those rules are the validator's own, so that "the first
    /// rule broken is" means the same wherever a request was refused.
    fn settled(&mut self, outcome: Result<String, Failure>) {
        match outcome {
            Ok(answer) => self.answer = Some(answer),
            Err(failure) => {
                if let Some(broken) = broken_by(&failure) {
                    self.broken = broken.to_vec();
                    self.rules_checked = 0;
                }
                self.failure = Some(failure);
            }
        }
    }

    /// Everything that happened, in order, as the behaviours and handlers recorded it.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    fn happened(&self) -> Vec<String> {
        self.trace.lock().expect("the trace").happened.clone()
    }

    /// Every request handled, in order, by the name of its handler.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    fn handled(&self) -> Vec<String> {
        self.trace.lock().expect("the trace").handled.clone()
    }

    /// The broken rule the scenario named last.
    ///
    /// # Panics
    ///
    /// Where no rule has been named yet.
    fn current_rule(&self) -> &BrokenRule {
        assert!(self.rules_checked > 0, "No rule has been named yet.");
        &self.broken[self.rules_checked - 1]
    }

    /// Checks the rule broken at `position` is `code`, and counts the rules before it as checked.
    ///
    /// # Panics
    ///
    /// Where fewer rules were broken than `position`, or the one at `position` is another.
    fn rule_broken(&mut self, position: usize, code: &str) {
        let rule = self
            .broken
            .get(position)
            .unwrap_or_else(|| panic!("Only {} rules were broken.", self.broken.len()));
        assert_eq!(rule.code, code);
        self.rules_checked = position + 1;
        self.fields_named = 0;
    }
}

// Registering ------------------------------------------------------------

/// Registers a handler for the example command.
///
/// # Panics
///
/// Where a handler is already registered for the example command.
#[given(expr = "a handler registered for the example command")]
fn handler_for_example_command(world: &mut Requests) {
    let handler = world.example_command_handler("handled");
    world.mediator.handle_command(handler).expect("registered");
}

/// Registers a handler for the example command that answers `answer`.
///
/// # Panics
///
/// Where a handler is already registered for the example command.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a handler registered for the example command that answers {string}")]
fn handler_for_example_command_answering(world: &mut Requests, answer: String) {
    let handler = world.example_command_handler(&answer);
    world.mediator.handle_command(handler).expect("registered");
}

/// Registers a handler for the example command that fails.
///
/// # Panics
///
/// Where a handler is already registered for the example command.
#[given(expr = "a handler registered for the example command that fails")]
fn handler_for_example_command_failing(world: &mut Requests) {
    let handler = world.example_command_handler("never answered").failing();
    world.mediator.handle_command(handler).expect("registered");
}

/// Registers a handler for the other command.
///
/// # Panics
///
/// Where a handler is already registered for the other command.
#[given(expr = "a handler registered for the other command")]
fn handler_for_other_command(world: &mut Requests) {
    let handler = ExampleHandler::<OtherCommand>::new("other command", "handled", &world.trace);
    world.mediator.handle_command(handler).expect("registered");
}

/// Registers a handler for the other query.
///
/// # Panics
///
/// Where a handler is already registered for the other query.
#[given(expr = "a handler registered for the other query")]
fn handler_for_other_query(world: &mut Requests) {
    let handler = ExampleHandler::<OtherQuery>::new("other query", "found", &world.trace);
    world.mediator.handle_query(handler).expect("registered");
}

/// Registers a handler for the example query.
///
/// # Panics
///
/// Where a handler is already registered for the example query.
#[given(expr = "a handler registered for the example query")]
fn handler_for_example_query(world: &mut Requests) {
    let handler = world.example_query_handler("found");
    world.mediator.handle_query(handler).expect("registered");
}

/// Registers a handler for the example query that answers `answer`.
///
/// # Panics
///
/// Where a handler is already registered for the example query.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a handler registered for the example query that answers {string}")]
fn handler_for_example_query_answering(world: &mut Requests, answer: String) {
    let handler = world.example_query_handler(&answer);
    world.mediator.handle_query(handler).expect("registered");
}

#[given(expr = "no handler registered for the example command")]
#[given(expr = "no handler registered for the example query")]
fn no_handler(_world: &mut Requests) {}

#[when(expr = "another handler is registered for the example command")]
fn another_handler_for_example_command(world: &mut Requests) {
    let handler = ExampleHandler::<ExampleCommand>::new("second handler", "handled", &world.trace);
    let result = world.mediator.handle_command(handler);
    world.refused(result);
}

#[when(expr = "another handler is registered for the example query")]
fn another_handler_for_example_query(world: &mut Requests) {
    let handler = ExampleHandler::<ExampleQuery>::new("second handler", "found", &world.trace);
    let result = world.mediator.handle_query(handler);
    world.refused(result);
}

#[given(expr = "a handler that handles the example command")]
fn pending_command_handler(world: &mut Requests) {
    world.pending = Some(Pending::CommandHandler(
        world.example_command_handler("handled"),
    ));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a handler that handles the example command and answers {string}")]
fn pending_command_handler_answering(world: &mut Requests, answer: String) {
    world.pending = Some(Pending::CommandHandler(
        world.example_command_handler(&answer),
    ));
}

#[given(expr = "a handler that handles the example query")]
fn pending_query_handler(world: &mut Requests) {
    world.pending = Some(Pending::QueryHandler(world.example_query_handler("found")));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a handler that handles the example query and answers {string}")]
fn pending_query_handler_answering(world: &mut Requests, answer: String) {
    world.pending = Some(Pending::QueryHandler(world.example_query_handler(&answer)));
}

/// Registers the handler the scenario made.
///
/// # Panics
///
/// Where no handler has been made and not yet registered, or one is already registered for its
/// request.
#[given(expr = "the handler is registered")]
#[when(expr = "the handler is registered")]
fn the_handler_is_registered(world: &mut Requests) {
    match world.pending.take() {
        Some(Pending::CommandHandler(handler)) => {
            world.mediator.handle_command(handler).expect("registered");
        }
        Some(Pending::QueryHandler(handler)) => {
            world.mediator.handle_query(handler).expect("registered");
        }
        _ => panic!("There is no handler to register."),
    }
}

#[given(expr = "a command behaviour called {string}")]
fn command_behaviour(world: &mut Requests, name: String) {
    let behaviour = Recording {
        name,
        trace: Arc::clone(&world.trace),
    };
    world.mediator.add_command_behaviour(behaviour);
}

#[given(expr = "a query behaviour called {string}")]
fn query_behaviour(world: &mut Requests, name: String) {
    let behaviour = Recording {
        name,
        trace: Arc::clone(&world.trace),
    };
    world.mediator.add_query_behaviour(behaviour);
}

#[given(expr = "a command behaviour that answers {string} without going further")]
fn answering_command_behaviour(world: &mut Requests, answer: String) {
    world.mediator.add_command_behaviour(Answering(answer));
}

// Validating ------------------------------------------------------------

// The one behaviour stands in both lines, as it does in the application.
#[given(expr = "a mediator whose requests are validated")]
fn validated_mediator(world: &mut Requests) {
    let validation = ValidationBehaviour::default();
    world.mediator.add_command_behaviour(validation.clone());
    world.mediator.add_query_behaviour(validation.clone());
    world.validation = Some(validation);
}

impl Requests {
    /// The validation the scenario put in the mediator's lines.
    ///
    /// # Panics
    ///
    /// Where the scenario's requests are not validated.
    fn validation(&self) -> &ValidationBehaviour {
        self.validation
            .as_ref()
            .expect("This scenario's requests are not validated.")
    }
}

/// Registers a validator for the example command.
///
/// # Panics
///
/// Where the scenario's requests are not validated, or a validator is already registered for the
/// example command.
#[given(expr = "a validator registered for the example command")]
fn validator_for_example_command(world: &mut Requests) {
    world
        .validation()
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

/// Registers a validator for the example query.
///
/// # Panics
///
/// Where the scenario's requests are not validated, or a validator is already registered for the
/// example query.
#[given(expr = "a validator registered for the example query")]
fn validator_for_example_query(world: &mut Requests) {
    world
        .validation()
        .register_query(ExampleQueryValidator)
        .expect("registered");
}

/// Registers a validator for the example command that panics whatever it is asked about.
///
/// # Panics
///
/// Where the scenario's requests are not validated, or a validator is already registered for the
/// example command.
#[given(expr = "a validator registered for the example command that panics")]
fn panicking_validator_for_example_command(world: &mut Requests) {
    world
        .validation()
        .register_command(PanickingCommandValidator)
        .expect("registered");
}

/// Registers another validator for the example command, keeping what it was refused with.
///
/// # Panics
///
/// Where the scenario's requests are not validated.
#[when(expr = "another validator is registered for the example command")]
fn another_validator_for_example_command(world: &mut Requests) {
    let result = world.validation().register_command(ExampleCommandValidator);
    world.refused(result);
}

/// Registers another validator for the example query, keeping what it was refused with.
///
/// # Panics
///
/// Where the scenario's requests are not validated.
#[when(expr = "another validator is registered for the example query")]
fn another_validator_for_example_query(world: &mut Requests) {
    let result = world.validation().register_query(ExampleQueryValidator);
    world.refused(result);
}

#[given(expr = "a validator that validates the example command")]
fn pending_command_validator(world: &mut Requests) {
    world.pending = Some(Pending::CommandValidator);
}

#[given(expr = "a validator that validates the example query")]
fn pending_query_validator(world: &mut Requests) {
    world.pending = Some(Pending::QueryValidator);
}

/// Registers the validator the scenario made.
///
/// # Panics
///
/// Where the scenario's requests are not validated, no validator has been made and not yet
/// registered, or one is already registered for its request.
#[given(expr = "the validator is registered")]
fn the_validator_is_registered(world: &mut Requests) {
    let pending = world.pending.take();
    let validation = world.validation();
    match pending {
        Some(Pending::CommandValidator) => validation
            .register_command(ExampleCommandValidator)
            .expect("registered"),
        Some(Pending::QueryValidator) => validation
            .register_query(ExampleQueryValidator)
            .expect("registered"),
        _ => panic!("There is no validator to register."),
    }
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut Requests) {
    world.range = Some(ExampleRange::default());
}

/// Starts the example range at `start`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Requests, start: i64) {
    world.range().start = Some(start);
}

/// Ends the example range at `end`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut Requests, end: i64) {
    world.range().end = Some(end);
}

// Handing requests in ----------------------------------------------------

/// Sends the example command, keeping what came of it.
///
/// # Panics
///
/// Where sending it panics, as `Mediator::send` says: a handler or a behaviour panics, as one does
/// where the trace's lock is poisoned.
#[when(expr = "the example command is sent")]
async fn example_command_sent(world: &mut Requests) {
    let outcome = world
        .mediator
        .send(ExampleCommand::asked_for(ExampleRange::default()))
        .await;
    world.settled(outcome);
}

/// Sends the other command, keeping what came of it.
///
/// # Panics
///
/// Where sending it panics, as `Mediator::send` says: a handler or a behaviour panics, as one does
/// where the trace's lock is poisoned.
#[when(expr = "the other command is sent")]
async fn other_command_sent(world: &mut Requests) {
    let outcome = world.mediator.send(OtherCommand::asked_for()).await;
    world.settled(outcome);
}

/// Asks the example query, keeping what came of it.
///
/// # Panics
///
/// Where asking it panics, as `Mediator::query` says: a handler or a behaviour panics, as one does
/// where the trace's lock is poisoned.
#[when(expr = "the example query is asked")]
async fn example_query_asked(world: &mut Requests) {
    let outcome = world
        .mediator
        .query(ExampleQuery {
            range: ExampleRange::default(),
        })
        .await;
    world.settled(outcome);
}

/// Asks the other query, keeping what came of it.
///
/// # Panics
///
/// Where asking it panics, as `Mediator::query` says: a handler or a behaviour panics, as one does
/// where the trace's lock is poisoned.
#[when(expr = "the other query is asked")]
async fn other_query_asked(world: &mut Requests) {
    let outcome = world.mediator.query(OtherQuery).await;
    world.settled(outcome);
}

/// Sends the example command for the example range, keeping what came of it.
///
/// # Panics
///
/// Where no example range has been given, or sending it panics, as `Mediator::send` says: a handler
/// or a behaviour panics, as one does where the trace's lock is poisoned.
#[when(expr = "the example command is sent for the example range")]
async fn example_command_sent_for_range(world: &mut Requests) {
    let range = *world.range();
    let outcome = world.mediator.send(ExampleCommand::asked_for(range)).await;
    world.settled(outcome);
}

/// Sends the example command for the example range as a request of its own, as the site serves
/// each, so that a panic in it ends that request alone and is kept as what came of it.
///
/// # Panics
///
/// Where no example range has been given.
#[when(expr = "the example command is sent for the example range in a request of its own")]
async fn example_command_sent_for_range_on_its_own(world: &mut Requests) {
    let range = *world.range();
    // The site's server runs each request on a task of its own, where a panic ends that task and
    // nothing else; catching it here stands for that without a runtime to spawn on.
    let sent = AssertUnwindSafe(world.mediator.send(ExampleCommand::asked_for(range)))
        .catch_unwind()
        .await;
    match sent {
        Ok(outcome) => world.settled(outcome),
        Err(_) => world.panicked = true,
    }
}

/// Asks the example query for the example range, keeping what came of it.
///
/// # Panics
///
/// Where no example range has been given, or asking it panics, as `Mediator::query` says: a handler
/// or a behaviour panics, as one does where the trace's lock is poisoned.
#[when(expr = "the example query is asked for the example range")]
async fn example_query_asked_for_range(world: &mut Requests) {
    let range = *world.range();
    let outcome = world.mediator.query(ExampleQuery { range }).await;
    world.settled(outcome);
}

// What came of it --------------------------------------------------------

/// Checks the example command's handler, and nothing else, handled a request.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or anything
/// other than the example command alone was handled.
#[then(expr = "the example command's handler has handled it")]
fn example_command_handled(world: &mut Requests) {
    assert_eq!(world.handled(), ["example command"]);
}

/// Checks the request sent on its own panicked.
///
/// # Panics
///
/// Where it did not.
#[then(expr = "that request panicked")]
fn that_request_panicked(world: &mut Requests) {
    assert!(world.panicked, "The request did not panic.");
}

/// Checks the request handed in was answered with `answer`.
///
/// # Panics
///
/// Where handing the request in failed, or it was answered with something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer is {string}")]
fn the_answer_is(world: &mut Requests, answer: String) {
    assert!(
        world.failure.is_none(),
        "Expected an answer, and it failed: {:?}",
        world.failure
    );
    assert_eq!(world.answer.as_deref(), Some(answer.as_str()));
}

/// Checks the other command's handler was not called.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or the other
/// command was handled.
#[then(expr = "the other command's handler has not been called")]
fn other_command_not_called(world: &mut Requests) {
    assert!(!world.handled().contains(&"other command".to_owned()));
}

/// Checks the example command's handler was not called.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or the example
/// command was handled.
#[then(expr = "the example command's handler has not been called")]
fn example_command_not_called(world: &mut Requests) {
    assert!(!world.handled().contains(&"example command".to_owned()));
}

/// Checks the example query's handler was not called.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or the example
/// query was handled.
#[then(expr = "the example query's handler has not been called")]
fn example_query_not_called(world: &mut Requests) {
    assert!(!world.handled().contains(&"example query".to_owned()));
}

/// Any refusal that says why by a code, rather than only the mediator's: the same words are used
/// of whatever else refuses, and a code is the contract wherever it comes from.
///
/// # Panics
///
/// Where nothing failed, or the failure says another code, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "registering it is refused with {string}")]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Requests, code: String) {
    let failure = world
        .failure
        .as_ref()
        .expect("Expected a refusal, and got an answer.");
    assert_eq!(
        code_of(failure),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

/// Checks sending failed with the very failure the handler was made to fail with.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, the handler was
/// not made to fail, sending did not fail, or it failed with something other than the handler's own
/// failure.
#[then(expr = "sending it fails with the handler's own failure")]
fn fails_with_the_handlers_failure(world: &mut Requests) {
    let planted = world
        .trace
        .lock()
        .expect("the trace")
        .planted
        .clone()
        .expect("The handler was not made to fail.");
    let failure = world.failure.as_ref().expect("It did not fail.");
    let own = failure
        .downcast_ref::<PlantedFailure>()
        .expect("The failure was not the handler's own.");
    assert_eq!(own.0, planted);
}

/// Checks what happened first, and counts it as checked.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or something
/// else happened first, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first thing to happen is {string}")]
fn first_thing(world: &mut Requests, what: String) {
    assert_eq!(world.happened().first(), Some(&what));
    world.happened_checked = 1;
}

/// Checks what happened after what was checked, and counts it as checked.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or something
/// else happened next, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the next thing to happen is {string}")]
fn next_thing(world: &mut Requests, what: String) {
    assert_eq!(world.happened().get(world.happened_checked), Some(&what));
    world.happened_checked += 1;
}

/// Checks nothing happened after what was checked.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or something
/// happened after what was checked.
#[then(expr = "nothing else happens")]
fn nothing_else(world: &mut Requests) {
    assert_eq!(
        world.happened()[world.happened_checked..],
        [] as [String; 0]
    );
}

/// Checks the behaviour `name` saw the failure on its way out.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or the behaviour
/// `name` did not see the failure.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} saw the failure on its way out")]
fn saw_the_failure(world: &mut Requests, name: String) {
    assert!(
        world
            .happened()
            .contains(&format!("{name}, saw the failure")),
        "{name} did not see the failure."
    );
}

/// Checks nothing called `name` happened.
///
/// # Panics
///
/// Where the trace's lock is poisoned, something having panicked while it held it, or something
/// called `name` happened.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "nothing called {string} happens")]
fn nothing_called(world: &mut Requests, name: String) {
    let prefix = format!("{name},");
    let called: Vec<String> = world
        .happened()
        .into_iter()
        .filter(|what| what.starts_with(&prefix))
        .collect();
    assert!(called.is_empty(), "{called:?} happened.");
}

/// Checks the first rule broken, and counts it as checked.
///
/// # Panics
///
/// Where no rule is broken, or the first is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first rule broken is {string}")]
fn first_rule_broken(world: &mut Requests, code: String) {
    world.rule_broken(0, &code);
}

/// Checks the rule broken after those checked, and counts it as checked.
///
/// # Panics
///
/// Where no rule is broken after those checked, or the next is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the next rule broken is {string}")]
fn next_rule_broken(world: &mut Requests, code: String) {
    let position = world.rules_checked;
    world.rule_broken(position, &code);
}

/// Checks no rule is broken beyond those checked.
///
/// # Panics
///
/// Where more rules are broken than those checked.
#[then(expr = "no other rule is broken")]
fn no_other_rule_broken(world: &mut Requests) {
    assert_eq!(world.broken.len(), world.rules_checked);
}

/// Checks the rule named last reads `field`, and counts it as named.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule named last does not read `field`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it reads the field {string}")]
fn it_reads_the_field(world: &mut Requests, field: String) {
    assert!(
        world
            .current_rule()
            .fields
            .iter()
            .any(|read| *read == field)
    );
    world.fields_named += 1;
}

/// Checks the rule named last reads no field but those named.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule named last reads fields other than those named.
#[then(expr = "it reads no other field")]
fn it_reads_no_other_field(world: &mut Requests) {
    assert_eq!(world.current_rule().fields.len(), world.fields_named);
}
