//! What stands behind the breached password check's feature and Have I Been Pwned's, and the steps
//! the second adds to the first: "a breached password check" is the Have I Been Pwned check asking
//! a fake of the service on a port of its own, and told to wait only briefly for it. The world and
//! the steps every check is held to are the application's
//! (`specs/application/support/ports/accounts/breach_checking.rs`). Included by the steps of both
//! features.
use std::sync::Arc;
use std::time::Duration;

use crate::breach_checking::{Checking, Service};
use crate::fake_have_i_been_pwned::{Answering, FakeHaveIBeenPwned};
use crate::opaque::Opaque;
use croquetscores_infrastructure::passwords::have_i_been_pwned::{
    HaveIBeenPwnedPasswords, sha1_of,
};
use cucumber::{given, then};
use sha1::{Digest, Sha1};

// Long enough that a fake answering at once on the same machine is never too late, and short
// enough that a scenario about a service that is not there is over quickly.
const SCENARIOS_WAIT: Duration = Duration::from_millis(500);

// The fake is told the hash of exactly what it is given; nothing listening is as unreachable as a
// service gets.
impl Service for FakeHaveIBeenPwned {
    /// From now on, `password`, spelled exactly as it is given, has been breached.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    fn knows_breached(&self, password: &str) {
        self.knows(hex::encode_upper(Sha1::digest(password.as_bytes())));
    }

    fn cannot_be_reached(&self) {
        self.stop();
    }
}

/// Starts a fake of Have I Been Pwned, and a check that asks it and waits for it only briefly.
///
/// # Panics
///
/// Where the fake cannot be started, as `FakeHaveIBeenPwned::start` says, or where the check
/// refuses the fake's address.
#[given(expr = "a breached password check")]
#[given(expr = "a fake of Have I Been Pwned")]
async fn a_breached_password_check(world: &mut Checking) {
    let fake = Arc::new(FakeHaveIBeenPwned::start().await);
    world.check = Some(Opaque(Arc::new(
        HaveIBeenPwnedPasswords::new(&fake.range(), SCENARIOS_WAIT).expect("a check"),
    )));
    world.service = Some(Opaque(Arc::clone(&fake) as Arc<dyn Service>));
    world.behind.put(fake);
}

/// The fake of Have I Been Pwned the check asks.
///
/// # Panics
///
/// As `Opaque::get` does: where no fake of Have I Been Pwned was stood up behind the world.
fn fake(world: &Checking) -> &FakeHaveIBeenPwned {
    world.behind.get::<Arc<FakeHaveIBeenPwned>>()
}

// What asking an outside service adds ------------------------------------

/// The SHA-1 of the last password checked, as the service writes hashes.
///
/// # Panics
///
/// Where nothing has been checked yet.
fn its_sha1(world: &Checking) -> String {
    sha1_of(
        world
            .last_checked
            .as_deref()
            .expect("Nothing has been checked."),
    )
}

/// Tells the fake of a breached hash that starts as the SHA-1 of `password` does for `shared`
/// characters, and differs after them.
///
/// # Panics
///
/// Where `shared` is more than the 40 characters of a SHA-1, where no fake was stood up behind the
/// world, or where a lock on what the fake was told has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "a breached hash sharing the first {int} characters of the SHA-1 of {string} is known"
)]
fn a_hash_sharing_the_start(world: &mut Checking, shared: usize, password: String) {
    let hash = sha1_of(&password);
    let (start, rest) = hash.split_at(shared);
    // The same start, and a rest that is not this password's.
    let other_rest = if rest.starts_with('0') { "1" } else { "0" }.repeat(rest.len());
    fake(world).knows(format!("{start}{other_rest}"));
}

/// Tells the fake to answer only once the check has stopped waiting.
///
/// # Panics
///
/// Where no fake was stood up behind the world, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "the fake answers only after the check has stopped waiting")]
fn answers_late(world: &mut Checking) {
    fake(world).answers(Answering::Late(SCENARIOS_WAIT * 4));
}

/// Tells the fake to answer with a failure.
///
/// # Panics
///
/// Where no fake was stood up behind the world, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "the fake answers with a failure")]
fn answers_with_a_failure(world: &mut Checking) {
    fake(world).answers(Answering::Failure);
}

/// Tells the fake to answer with a page rather than a list.
///
/// # Panics
///
/// Where no fake was stood up behind the world, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "the fake answers with a page rather than a list")]
fn answers_with_a_page(world: &mut Checking) {
    fake(world).answers(Answering::Page);
}

/// Tells the fake to answer with far more than any list holds.
///
/// # Panics
///
/// Where no fake was stood up behind the world, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "the fake answers with far more than any list holds")]
fn answers_with_too_much(world: &mut Checking) {
    fake(world).answers(Answering::TooMuch);
}

/// Tells the fake to answer with nothing.
///
/// # Panics
///
/// Where no fake was stood up behind the world, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "the fake answers with nothing")]
fn answers_with_nothing(world: &mut Checking) {
    fake(world).answers(Answering::Nothing);
}

/// Checks the fake was asked once, about the first `sent` characters of the SHA-1 of the last
/// password checked.
///
/// # Panics
///
/// Where the fake was asked other than once, or about anything else; where nothing has been checked
/// yet, or `sent` is more than the 40 characters of a SHA-1; where no fake was stood up behind the
/// world; or where a lock on what the fake was told has been poisoned by a panic while it was held.
#[then(expr = "the fake was asked about the first {int} characters of its SHA-1")]
fn asked_about_the_start(world: &mut Checking, sent: usize) {
    let start = its_sha1(world)[..sent].to_owned();
    let asked = fake(world).sent();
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

/// Checks nothing the fake was sent contains `said`.
///
/// # Panics
///
/// Where something the fake was sent contains `said`, where no fake was stood up behind the world,
/// or where a lock on what the fake was told has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "nothing the fake was sent contains {string}")]
fn sent_nothing_containing(world: &mut Checking, said: String) {
    for sent in fake(world).sent() {
        assert!(!sent.contains(&said), "It was sent {sent}.");
    }
}

// In either case, since a hash written in small letters is the same hash.
/// Checks nothing the fake was sent contains the whole SHA-1 of the last password checked.
///
/// # Panics
///
/// Where something the fake was sent contains the whole SHA-1 of the last password checked, in
/// either case; where nothing has been checked yet; where no fake was stood up behind the world; or
/// where a lock on what the fake was told has been poisoned by a panic while it was held.
#[then(expr = "nothing the fake was sent contains the whole of its SHA-1")]
fn sent_nothing_of_the_whole_hash(world: &mut Checking) {
    let whole = its_sha1(world);
    for sent in fake(world).sent() {
        let sent = sent.to_uppercase();
        assert!(!sent.contains(&whole), "It was sent the whole hash.");
    }
}
