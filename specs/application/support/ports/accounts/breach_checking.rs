//! The world and the steps of the breached password check's feature, which Have I Been Pwned's is
//! held to as well, adding steps of its own: so they are written in the same words, and each step
//! is defined once, here. What stands behind "a breached password check", and the service it asks,
//! is for the infrastructure's steps to say
//! (`specs/infrastructure/support/passwords/have_i_been_pwned.rs`), since the feature is written
//! for any check and these steps may name none. Included by the steps of both features.
use std::sync::Arc;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

use crate::opaque::{Behind, Opaque};

/// What a scenario tells the service the check asks, whatever that service is.
pub trait Service: Send + Sync {
    /// From now on, `password`, spelled exactly as it is given, has been breached.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what they are told cannot be kept, as the fake of Have I
    /// Been Pwned does where a lock on what it was told has been poisoned.
    fn knows_breached(&self, password: &str);

    /// From now on, the service cannot be reached.
    fn cannot_be_reached(&self);
}

/// The world of the breached password check's features.
#[derive(Debug, Default, World)]
pub struct Checking {
    /// The breached password check the scenario asks.
    pub check: Option<Opaque<Arc<dyn BreachedPasswords>>>,
    /// The service the check asks, told what the scenario says of it.
    pub service: Option<Opaque<Arc<dyn Service>>>,
    /// What the infrastructure's steps stood up behind the check.
    pub behind: Behind,
    breached: Option<bool>,
    /// The password last checked, spelled as it was checked.
    pub last_checked: Option<String>,
    failure: Option<Failure>,
}

impl Checking {
    /// The service the check asks.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a service for the check to ask.
    fn service(&self) -> &dyn Service {
        self.service
            .as_ref()
            .expect("There is no service to tell.")
            .0
            .as_ref()
    }

    /// Checks `password`, keeping whether it was found to have been breached or what the check
    /// failed with.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a breached password check.
    async fn checked(&mut self, password: &str) {
        self.last_checked = Some(password.to_owned());
        let check = Arc::clone(
            &self
                .check
                .as_ref()
                .expect("There is no breached password check.")
                .0,
        );
        match check.is_breached(password).await {
            Ok(breached) => {
                self.breached = Some(breached);
                self.failure = None;
            }
            Err(failure) => {
                self.breached = None;
                self.failure = Some(failure);
            }
        }
    }

    /// Whether the last check found the password to have been breached.
    ///
    /// # Panics
    ///
    /// Where nothing has been checked yet, or the last check failed.
    fn found(&self) -> bool {
        self.breached
            .unwrap_or_else(|| panic!("Nothing was found: {:?}", self.failure))
    }
}

// The service is told exactly what the scenario said, spelled however the scenario spelled it:
// whether the check asks about the same password spelled another way is the check's to get right.
/// Tells the service `password` has been breached.
///
/// # Panics
///
/// Where nothing has stood up a service for the check to ask, or the service cannot keep what it
/// is told, as `Service::knows_breached` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is known to have been breached")]
fn known_to_have_been_breached(world: &mut Checking, password: String) {
    world.service().knows_breached(&password);
}

/// Tells the service `password`, with its accent typed as part of the letter, has been breached.
///
/// # Panics
///
/// Where nothing has stood up a service for the check to ask, or the service cannot keep what it
/// is told, as `Service::knows_breached` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "{string} with its accent typed as part of the letter is known to have been breached"
)]
fn known_breached_as_one_character(world: &mut Checking, password: String) {
    world
        .service()
        .knows_breached(&password.nfc().collect::<String>());
}

/// Makes the service the check asks unreachable.
///
/// # Panics
///
/// Where nothing has stood up a service for the check to ask.
#[given(expr = "the service cannot be reached")]
fn the_service_cannot_be_reached(world: &mut Checking) {
    world.service().cannot_be_reached();
}

/// Checks `password`.
///
/// # Panics
///
/// Where nothing has stood up a breached password check.
#[when(expr = "{string} is checked")]
async fn is_checked(world: &mut Checking, password: String) {
    world.checked(&password).await;
}

/// Checks `password`, with its accent typed after the letter.
///
/// # Panics
///
/// Where nothing has stood up a breached password check.
#[when(expr = "{string} with its accent typed after the letter is checked")]
async fn checked_as_letter_then_accent(world: &mut Checking, password: String) {
    world.checked(&password.nfd().collect::<String>()).await;
}

/// Checks the password was found to have been breached.
///
/// # Panics
///
/// Where it was not, nothing has been checked yet, or the check failed.
#[then(expr = "it is found to have been breached")]
fn it_is_found(world: &mut Checking) {
    assert!(world.found(), "It was not found to have been breached.");
}

/// Checks the password was not found to have been breached.
///
/// # Panics
///
/// Where it was, nothing has been checked yet, or the check failed.
#[then(expr = "it is not found to have been breached")]
fn it_is_not_found(world: &mut Checking) {
    assert!(!world.found(), "It was found to have been breached.");
}

/// Checks the last check was refused with `code`.
///
/// # Panics
///
/// Where it was answered, or failed with another code or with something other than a refusal.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the check is refused with {string}")]
fn the_check_is_refused_with(world: &mut Checking, code: String) {
    let failure = world.failure.as_ref().unwrap_or_else(|| {
        panic!(
            "Expected a refusal, and got an answer: {:?}",
            world.breached
        )
    });
    let refused = failure.downcast_ref::<Refused>();
    assert_eq!(
        refused.map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}
