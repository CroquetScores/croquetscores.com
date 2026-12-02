// The world and the steps of the breached password check's feature, which Have I Been Pwned's is
// held to as well, adding steps of its own: so they are written in the same words, and each step is
// defined once, here. What stands behind "a breached password check", and the service it asks, is
// for the infrastructure's steps to say (specs/rust/infrastructure/support/have_i_been_pwned.rs),
// since the feature is written for any check and these steps may name none. Included by the steps
// of both features.
use std::sync::Arc;

use croquetscores_application::breached_passwords::BreachedPasswords;
use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

use crate::opaque::{Behind, Opaque};

// What a scenario tells the service the check asks, whatever that service is.
pub trait Service: Send + Sync {
    // From now on, `password`, spelled exactly as it is given, has been breached.
    fn knows_breached(&self, password: &str);

    // From now on, the service cannot be reached.
    fn cannot_be_reached(&self);
}

#[derive(Debug, Default, World)]
pub struct Checking {
    pub check: Option<Opaque<Arc<dyn BreachedPasswords>>>,
    pub service: Option<Opaque<Arc<dyn Service>>>,
    pub behind: Behind,
    breached: Option<bool>,
    pub last_checked: Option<String>,
    failure: Option<Failure>,
}

impl Checking {
    fn service(&self) -> &dyn Service {
        self.service
            .as_ref()
            .expect("There is no service to tell.")
            .0
            .as_ref()
    }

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

    fn found(&self) -> bool {
        self.breached
            .unwrap_or_else(|| panic!("Nothing was found: {:?}", self.failure))
    }
}

// The service is told exactly what the scenario said, spelled however the scenario spelled it:
// whether the check asks about the same password spelled another way is the check's to get right.
#[given(expr = "{string} is known to have been breached")]
fn known_to_have_been_breached(world: &mut Checking, password: String) {
    world.service().knows_breached(&password);
}

#[given(
    expr = "{string} with its accent typed as part of the letter is known to have been breached"
)]
fn known_breached_as_one_character(world: &mut Checking, password: String) {
    world
        .service()
        .knows_breached(&password.nfc().collect::<String>());
}

#[given(expr = "the service cannot be reached")]
fn the_service_cannot_be_reached(world: &mut Checking) {
    world.service().cannot_be_reached();
}

#[when(expr = "{string} is checked")]
async fn is_checked(world: &mut Checking, password: String) {
    world.checked(&password).await;
}

#[when(expr = "{string} with its accent typed after the letter is checked")]
async fn checked_as_letter_then_accent(world: &mut Checking, password: String) {
    world.checked(&password.nfd().collect::<String>()).await;
}

#[then(expr = "it is found to have been breached")]
fn it_is_found(world: &mut Checking) {
    assert!(world.found(), "It was not found to have been breached.");
}

#[then(expr = "it is not found to have been breached")]
fn it_is_not_found(world: &mut Checking) {
    assert!(!world.found(), "It was found to have been breached.");
}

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
