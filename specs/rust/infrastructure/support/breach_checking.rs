// The world and the steps of the breached password check's feature and Have I Been Pwned's, which is
// held to every scenario of the first and adds its own: so they are written in the same words, and
// each step is defined once, here. What stands behind "a breached password check" is the Have I Been
// Pwned check asking a fake of the service on a port of its own, and told to wait only briefly for
// it. Included by the steps of both features.
use std::time::Duration;

use crate::fake_have_i_been_pwned::{Answering, FakeHaveIBeenPwned};
use croquetscores_application::breached_passwords::BreachedPasswords;
use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::have_i_been_pwned_passwords::{HaveIBeenPwnedPasswords, sha1_of};
use cucumber::{World, given, then, when};
use sha1::{Digest, Sha1};
use unicode_normalization::UnicodeNormalization;

// Long enough that a fake answering at once on the same machine is never too late, and short
// enough that a scenario about a service that is not there is over quickly.
const SCENARIOS_WAIT: Duration = Duration::from_millis(500);

#[derive(Debug, Default, World)]
pub struct Checking {
    fake: Option<FakeHaveIBeenPwned>,
    check: Option<HaveIBeenPwnedPasswords>,
    breached: Option<bool>,
    last_checked: Option<String>,
    failure: Option<Failure>,
}

impl Checking {
    fn fake(&self) -> &FakeHaveIBeenPwned {
        self.fake
            .as_ref()
            .expect("There is no fake of Have I Been Pwned.")
    }

    // The fake is told the hash of exactly what the scenario said, spelled however the scenario
    // spelled it: whether the check asks about the same password spelled another way is the
    // check's to get right, so this does not go through the check's own hashing.
    fn known_breached(&self, password: &str) {
        self.fake()
            .knows(hex::encode_upper(Sha1::digest(password.as_bytes())));
    }

    async fn checked(&mut self, password: &str) {
        self.last_checked = Some(password.to_owned());
        let check = self
            .check
            .as_ref()
            .expect("There is no breached password check.");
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

#[given(expr = "a breached password check")]
#[given(expr = "a fake of Have I Been Pwned")]
async fn a_breached_password_check(world: &mut Checking) {
    let fake = FakeHaveIBeenPwned::start().await;
    world.check =
        Some(HaveIBeenPwnedPasswords::new(&fake.range(), SCENARIOS_WAIT).expect("a check"));
    world.fake = Some(fake);
}

#[given(expr = "{string} is known to have been breached")]
fn known_to_have_been_breached(world: &mut Checking, password: String) {
    world.known_breached(&password);
}

#[given(
    expr = "{string} with its accent typed as part of the letter is known to have been breached"
)]
fn known_breached_as_one_character(world: &mut Checking, password: String) {
    world.known_breached(&password.nfc().collect::<String>());
}

// Nothing listening is as unreachable as a service gets.
#[given(expr = "the service cannot be reached")]
fn the_service_cannot_be_reached(world: &mut Checking) {
    world.fake().stop();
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

// What asking an outside service adds ------------------------------------

impl Checking {
    // The SHA-1 of the last password checked, as the service writes hashes.
    fn its_sha1(&self) -> String {
        sha1_of(
            self.last_checked
                .as_deref()
                .expect("Nothing has been checked."),
        )
    }
}

#[given(
    expr = "a breached hash sharing the first {int} characters of the SHA-1 of {string} is known"
)]
fn a_hash_sharing_the_start(world: &mut Checking, shared: usize, password: String) {
    let hash = sha1_of(&password);
    let (start, rest) = hash.split_at(shared);
    // The same start, and a rest that is not this password's.
    let other_rest = if rest.starts_with('0') { "1" } else { "0" }.repeat(rest.len());
    world.fake().knows(format!("{start}{other_rest}"));
}

#[given(expr = "the fake answers only after the check has stopped waiting")]
fn answers_late(world: &mut Checking) {
    world.fake().answers(Answering::Late(SCENARIOS_WAIT * 4));
}

#[given(expr = "the fake answers with a failure")]
fn answers_with_a_failure(world: &mut Checking) {
    world.fake().answers(Answering::Failure);
}

#[given(expr = "the fake answers with a page rather than a list")]
fn answers_with_a_page(world: &mut Checking) {
    world.fake().answers(Answering::Page);
}

#[given(expr = "the fake answers with far more than any list holds")]
fn answers_with_too_much(world: &mut Checking) {
    world.fake().answers(Answering::TooMuch);
}

#[given(expr = "the fake answers with nothing")]
fn answers_with_nothing(world: &mut Checking) {
    world.fake().answers(Answering::Nothing);
}

#[then(expr = "the fake was asked about the first {int} characters of its SHA-1")]
fn asked_about_the_start(world: &mut Checking, sent: usize) {
    let start = world.its_sha1()[..sent].to_owned();
    let asked = world.fake().sent();
    assert_eq!(asked.len(), 1, "It was asked {asked:?}.");
    let path = asked[0]
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    assert!(
        path.ends_with(&format!("/{start}")),
        "It was asked about {path}."
    );
}

#[then(expr = "nothing the fake was sent contains {string}")]
fn sent_nothing_containing(world: &mut Checking, said: String) {
    for sent in world.fake().sent() {
        assert!(!sent.contains(&said), "It was sent {sent}.");
    }
}

// In either case, since a hash written in small letters is the same hash.
#[then(expr = "nothing the fake was sent contains the whole of its SHA-1")]
fn sent_nothing_of_the_whole_hash(world: &mut Checking) {
    let whole = world.its_sha1();
    for sent in world.fake().sent() {
        let sent = sent.to_uppercase();
        assert!(!sent.contains(&whole), "It was sent the whole hash.");
    }
}
