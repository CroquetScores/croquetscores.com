//! Asks each request's rules about it on its way in, and refuses one that breaks any of them before
//! anything behind this in the line of behaviours sees it: its handler, and a command's
//! transaction among them. A request that was never going to be carried out costs nothing but the
//! asking.
//!
//! One behaviour stands in both lines, the commands' and the queries', and holds the rules for
//! requests of either kind.

use std::any::{TypeId, type_name};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use croquetscores_domain::refused::Refused;

use async_trait::async_trait;

use crate::mediator::behaviour::{About, Behaviour, Next, Outcome, Request};
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::Failure;
use crate::mediator::query_validator::QueryValidator;

/// The rules a request broke, carried as the cause of the refusal `Request.Invalid`. A request
/// refused for breaking its rules is refused as every refusal is, by a code, so whoever decides by
/// code treats it as the rest; this is what the refusal says beside its code. Whoever typed the
/// request is owed the whole list at once, not one fault per attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestInvalid {
    broken: Vec<BrokenRule>,
}

impl RequestInvalid {
    /// Every rule the request broke, in the order the rules are declared.
    #[must_use]
    pub fn broken(&self) -> &[BrokenRule] {
        &self.broken
    }
}

impl std::fmt::Display for RequestInvalid {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let codes: Vec<&str> = self.broken.iter().map(|rule| rule.code).collect();
        write!(formatter, "A request breaks {}.", codes.join(", "))
    }
}

impl std::error::Error for RequestInvalid {}

/// The refusal of a request that broke `broken`. Made here for a rule only a handler can ask, a
/// password breached, say, so that it comes back to whoever typed the request as every other broken
/// rule does.
#[must_use]
pub fn request_invalid(broken: Vec<BrokenRule>) -> Refused {
    let message = format!("A request breaks {} of its rules.", broken.len());
    Refused::because("Request.Invalid", message, RequestInvalid { broken })
}

/// The rules a failure says a request broke, or nothing where it is not the refusal for that.
#[must_use]
pub fn broken_by(failure: &Failure) -> Option<&[BrokenRule]> {
    let refused = failure.downcast_ref::<Refused>()?;
    let invalid = std::error::Error::source(refused)?.downcast_ref::<RequestInvalid>()?;
    Some(invalid.broken())
}

/// A validator, erased: asked about a request as its type, it answers with the rules it breaks.
/// Shared rather than owned, so that it can be taken out of the lock and asked after the lock is
/// let go of: a validator that panicked while the validators were locked would leave the lock
/// poisoned, and every request after it would fail.
type Check = Arc<dyn Fn(&Request) -> Vec<BrokenRule> + Send + Sync>;

/// The validators of the requests, each under the request it is for.
///
/// Cloning gives another handle on the same validators, so that the one behaviour can stand in
/// both lines of the mediator, as it does in the application, and validators can be registered
/// with it after it has been put there.
#[derive(Clone, Default)]
pub struct ValidationBehaviour {
    validators: Arc<Mutex<HashMap<TypeId, Check>>>,
}

impl std::fmt::Debug for ValidationBehaviour {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ValidationBehaviour")
            .finish_non_exhaustive()
    }
}

impl ValidationBehaviour {
    /// Asks `validator` about every command of the kind it names.
    ///
    /// # Errors
    ///
    /// `Validation.AlreadyValidated` when that kind already has a validator: a request has at most
    /// one, since two would leave which rules apply, and in what order, to registration.
    ///
    /// # Panics
    ///
    /// Never in practice: only where the validators' lock is poisoned, and nothing that holds it
    /// can panic, since no validator is asked while it is held.
    pub fn register_command<V: CommandValidator>(&self, validator: V) -> Result<(), Refused> {
        self.insert::<V::Command>(move |request| {
            validator.validate(
                request
                    .downcast_ref::<V::Command>()
                    .expect("a command validator is given the command it names"),
            )
        })
    }

    /// Asks `validator` about every query of the kind it names.
    ///
    /// # Errors
    ///
    /// `Validation.AlreadyValidated` when that kind already has a validator.
    ///
    /// # Panics
    ///
    /// Never in practice, as `register_command` says.
    pub fn register_query<V: QueryValidator>(&self, validator: V) -> Result<(), Refused> {
        self.insert::<V::Query>(move |request| {
            validator.validate(
                request
                    .downcast_ref::<V::Query>()
                    .expect("a query validator is given the query it names"),
            )
        })
    }

    fn insert<R: 'static>(
        &self,
        check: impl Fn(&Request) -> Vec<BrokenRule> + Send + Sync + 'static,
    ) -> Result<(), Refused> {
        let request = TypeId::of::<R>();
        let mut validators = self.validators.lock().expect("the validators");
        if validators.contains_key(&request) {
            return Err(Refused::new(
                "Validation.AlreadyValidated",
                format!(
                    "{} already has a validator, and a request has at most one.",
                    type_name::<R>()
                ),
            ));
        }
        validators.insert(request, Arc::new(check));
        Ok(())
    }
}

#[async_trait]
impl Behaviour for ValidationBehaviour {
    /// Hands `request` on where it breaks no rule its validator knows, and answers with the rules it
    /// breaks where it breaks any.
    ///
    /// # Panics
    ///
    /// Where the request's validator panics, as `CommandValidator::validate` says one may. The
    /// requests after it are validated as before, since no validator is asked while the
    /// validators are locked.
    async fn invoke<'a>(&self, request: &'a Request, _about: About, next: Next<'a>) -> Outcome {
        // A request nobody gave a validator is passed on as it is. Nothing invalid gets further by
        // that: whatever its handler makes from what it carries is required to be valid where it
        // is made, and fails there, as a mistake in the code that let it through.
        // The lock is let go of before the validator is asked, and before anything is waited on.
        let check = self
            .validators
            .lock()
            .expect("the validators")
            .get(&request.type_id())
            .map(Arc::clone);
        let broken = check.map_or_else(Default::default, |check| check(request));
        if broken.is_empty() {
            next().await
        } else {
            Err(Box::new(request_invalid(broken)))
        }
    }
}
