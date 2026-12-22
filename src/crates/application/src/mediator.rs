//! Hands each request to the one handler registered for it, by way of the behaviours its side runs.
//!
//! Commands and queries share the mediator and nothing else. They come in through separate doors,
//! have separate handlers and run separate behaviours, because a command is run inside a
//! transaction it writes in and has to commit, and a query inside one that cannot write.
//!
//! Handlers and behaviours are stored with their requests' types erased, since one map and one line
//! of behaviours hold every kind of request. The type a handler was registered for is the key it is
//! found under, so the request given back to it is always the one it names; that is why the
//! downcasts below cannot fail, and why they are `expect`s rather than failures.
//!
//! Handing a request in waits for its answer, since a handler waits on whatever it asks.
//!
//! Beneath it is what it hands on and what it hands back: what a command and a query say about
//! themselves, their handlers and validators, the behaviours a request passes through, and the
//! failure a request that is not answered comes back with.

pub mod behaviour;
pub mod broken_rule;
pub mod command;
pub mod command_handler;
pub mod command_validator;
pub mod failure;
pub mod query;
pub mod query_handler;
pub mod query_validator;
pub mod validation_behaviour;

use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_domain::refused::Refused;

use crate::mediator::behaviour::{About, Answering, Behaviour, Outcome, Request};
use crate::mediator::command::Command;
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;

/// A handler, erased: given the request as its type, and answering with the answer, boxed.
type ErasedHandler = Box<dyn for<'a> Fn(&'a Request) -> Answering<'a> + Send + Sync>;

/// The mediator: the handlers of every kind of request, and the behaviours each side runs.
#[derive(Default)]
pub struct Mediator {
    command_handlers: HashMap<TypeId, ErasedHandler>,
    query_handlers: HashMap<TypeId, ErasedHandler>,
    command_behaviours: Vec<Box<dyn Behaviour>>,
    query_behaviours: Vec<Box<dyn Behaviour>>,
}

impl std::fmt::Debug for Mediator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Mediator").finish_non_exhaustive()
    }
}

impl Mediator {
    /// Registers `handler` for the command it names.
    ///
    /// # Errors
    ///
    /// `Mediator.AlreadyHandled` when that command already has a handler: a request has exactly
    /// one, and two would leave which answers to the order they were registered in.
    #[expect(
        clippy::missing_panics_doc,
        reason = "the handler kept is given only the command it is kept under, so its `expect` holds"
    )]
    pub fn handle_command<H: CommandHandler>(&mut self, handler: H) -> Result<(), Refused> {
        // Shared with each answering, which outlives the call that starts it.
        let handler = Arc::new(handler);
        register(
            &mut self.command_handlers,
            TypeId::of::<H::Command>(),
            type_name::<H::Command>(),
            Box::new(move |request| {
                let handler = Arc::clone(&handler);
                Box::pin(async move {
                    let command = request
                        .downcast_ref::<H::Command>()
                        .expect("a command handler is given the command it names");
                    handler
                        .handle(command)
                        .await
                        .map(|answer| Box::new(answer) as Box<dyn Any + Send>)
                })
            }),
        )
    }

    /// Registers `handler` for the query it names.
    ///
    /// # Errors
    ///
    /// `Mediator.AlreadyHandled` when that query already has a handler.
    #[expect(
        clippy::missing_panics_doc,
        reason = "the handler kept is given only the query it is kept under, so its `expect` holds"
    )]
    pub fn handle_query<H: QueryHandler>(&mut self, handler: H) -> Result<(), Refused> {
        let handler = Arc::new(handler);
        register(
            &mut self.query_handlers,
            TypeId::of::<H::Query>(),
            type_name::<H::Query>(),
            Box::new(move |request| {
                let handler = Arc::clone(&handler);
                Box::pin(async move {
                    let query = request
                        .downcast_ref::<H::Query>()
                        .expect("a query handler is given the query it names");
                    handler
                        .handle(query)
                        .await
                        .map(|answer| Box::new(answer) as Box<dyn Any + Send>)
                })
            }),
        )
    }

    /// Adds a behaviour to the commands' line. Behaviours run in the order they are added, the
    /// first outermost.
    pub fn add_command_behaviour(&mut self, behaviour: impl Behaviour) {
        self.command_behaviours.push(Box::new(behaviour));
    }

    /// Adds a behaviour to the queries' line, in the same way.
    pub fn add_query_behaviour(&mut self, behaviour: impl Behaviour) {
        self.query_behaviours.push(Box::new(behaviour));
    }

    /// Sends `command` to its handler, by way of the commands' behaviours.
    ///
    /// # Errors
    ///
    /// `Mediator.Unhandled` when nothing handles the command, or whatever a behaviour or the
    /// handler fails with, unchanged.
    ///
    /// # Panics
    ///
    /// Where a behaviour answers for itself with something other than the command's answer, or
    /// where a behaviour or the handler panics.
    pub async fn send<C: Command>(&self, command: C) -> Result<C::Answer, Failure> {
        let handler = self
            .command_handlers
            .get(&TypeId::of::<C>())
            .ok_or_else(unhandled::<C>)?;
        let about = About {
            runs_its_own_transactions: command.runs_its_own_transactions(),
        };
        answer(run(&self.command_behaviours, &command, about, handler).await)
    }

    /// Asks `query` of its handler, by way of the queries' behaviours.
    ///
    /// # Errors
    ///
    /// `Mediator.Unhandled` when nothing answers the query, or whatever a behaviour or the handler
    /// fails with, unchanged.
    ///
    /// # Panics
    ///
    /// Where a behaviour answers for itself with something other than the query's answer, or
    /// where a behaviour or the handler panics.
    pub async fn query<Q: Query>(&self, query: Q) -> Result<Q::Answer, Failure> {
        let handler = self
            .query_handlers
            .get(&TypeId::of::<Q>())
            .ok_or_else(unhandled::<Q>)?;
        answer(run(&self.query_behaviours, &query, About::default(), handler).await)
    }
}

fn register(
    handlers: &mut HashMap<TypeId, ErasedHandler>,
    request: TypeId,
    name: &str,
    handler: ErasedHandler,
) -> Result<(), Refused> {
    if handlers.contains_key(&request) {
        return Err(Refused::new(
            "Mediator.AlreadyHandled",
            format!("{name} already has a handler, and a request has exactly one."),
        ));
    }
    handlers.insert(request, handler);
    Ok(())
}

// Each behaviour is given the rest of the way as `next`, so the first one added wraps everything
// after it: first to see the request going in, last to see the answer or the failure coming out.
fn run<'a>(
    behaviours: &'a [Box<dyn Behaviour>],
    request: &'a Request,
    about: About,
    handle: &'a ErasedHandler,
) -> Answering<'a> {
    match behaviours.split_first() {
        None => handle(request),
        Some((first, rest)) => first.invoke(
            request,
            about,
            Box::new(move || run(rest, request, about, handle)),
        ),
    }
}

// The answer is the request's own type: a handler answers with it by its type, and a behaviour
// that answers for itself answers with the request's answer, which is what its request is typed by.
fn answer<A: 'static>(outcome: Outcome) -> Result<A, Failure> {
    outcome.map(|answer| {
        *answer.downcast::<A>().unwrap_or_else(|_| {
            panic!("a request was answered with something other than its answer")
        })
    })
}

fn unhandled<R: 'static>() -> Failure {
    Box::new(Refused::new(
        "Mediator.Unhandled",
        format!("Nothing is registered to handle {}.", type_name::<R>()),
    ))
}
