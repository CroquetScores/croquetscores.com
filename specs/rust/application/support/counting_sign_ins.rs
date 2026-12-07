// The world and the steps of the failed sign ins' feature. What stands behind "a record of failed
// sign ins" is not for these steps to say, since the feature is written for any record: it is for
// whatever the runner puts beside them (failed_sign_ins_in_memory.rs, until the port has a record
// of its own).
use std::sync::Arc;

use croquetscores_application::failed_sign_ins::{FailedSignIns, MostAnHour, SignInAttempt};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::Opaque;

#[derive(Debug, Default, World)]
pub struct Counting {
    pub failed_sign_ins: Option<Opaque<Arc<dyn FailedSignIns>>>,
    most_by_email_address: Option<u32>,
    most_by_ip_address: Option<u32>,
    moment: Option<ReadOnlyDate>,
    // What came of each attempt the scenario made, in order.
    attempts: Vec<SignInAttempt>,
}

impl Counting {
    fn failed_sign_ins(&self) -> Arc<dyn FailedSignIns> {
        Arc::clone(
            &self
                .failed_sign_ins
                .as_ref()
                .expect("There is no record of failed sign ins.")
                .0,
        )
    }

    fn most_an_hour(&self) -> MostAnHour {
        MostAnHour {
            by_email_address: self
                .most_by_email_address
                .expect("No limit has been set for an email address."),
            by_ip_address: self
                .most_by_ip_address
                .expect("No limit has been set for an address."),
        }
    }

    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    async fn attempt(&mut self, email_address: &str, ip_address: &str, at: ReadOnlyDate) {
        let made = self
            .failed_sign_ins()
            .attempt(email_address, ip_address, at, self.most_an_hour())
            .await
            .expect("counted");
        self.attempts.push(made);
    }

    // The last attempt the scenario made, which is the one it is asking about.
    fn last_attempt(&self) -> &SignInAttempt {
        self.attempts.last().expect("No attempt has been made.")
    }
}

// The features write a moment as the old site's tests do, without the milliseconds.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

// The limits ----------------------------------------------------------------

#[given(expr = "at most {int} attempts an hour as one email address")]
fn most_by_email_address(world: &mut Counting, most: u32) {
    world.most_by_email_address = Some(most);
}

#[given(expr = "at most {int} attempts an hour from one address")]
fn most_by_ip_address(world: &mut Counting, most: u32) {
    world.most_by_ip_address = Some(most);
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Counting, written: String) {
    world.moment = Some(moment(&written));
}

// What has happened already --------------------------------------------------

#[given(expr = "an attempt was made as {string} from {string}")]
async fn was_made(world: &mut Counting, email_address: String, ip_address: String) {
    let at = world.moment();
    world.attempt(&email_address, &ip_address, at).await;
}

#[given(expr = "an attempt was made as {string} from {string} at {string}")]
async fn was_made_at(world: &mut Counting, email_address: String, ip_address: String, at: String) {
    world
        .attempt(&email_address, &ip_address, moment(&at))
        .await;
}

#[given(expr = "that attempt worked")]
async fn that_attempt_worked(world: &mut Counting) {
    let SignInAttempt::Written(written) = world.last_attempt().clone() else {
        panic!("That attempt was not written down.");
    };
    world
        .failed_sign_ins()
        .it_worked(&written)
        .await
        .expect("forgotten");
}

// Attempting -----------------------------------------------------------------

#[when(expr = "an attempt is made as {string} from {string}")]
async fn is_made(world: &mut Counting, email_address: String, ip_address: String) {
    let at = world.moment();
    world.attempt(&email_address, &ip_address, at).await;
}

// Both begun before either is answered, so that they race rather than one waiting for the other to
// be done with.
#[when(expr = "two attempts are made at once as {string} from {string}")]
async fn two_at_once(world: &mut Counting, email_address: String, ip_address: String) {
    let failed_sign_ins = world.failed_sign_ins();
    let (at, most_an_hour) = (world.moment(), world.most_an_hour());
    let (first, second) = futures::join!(
        failed_sign_ins.attempt(&email_address, &ip_address, at, most_an_hour),
        failed_sign_ins.attempt(&email_address, &ip_address, at, most_an_hour),
    );
    world.attempts.push(first.expect("counted"));
    world.attempts.push(second.expect("counted"));
}

// What came of it --------------------------------------------------------------

#[then(expr = "the attempt is let through")]
fn is_let_through(world: &mut Counting) {
    assert!(
        matches!(world.last_attempt(), SignInAttempt::Written(_)),
        "It was held."
    );
}

#[then(expr = "the attempt is held")]
fn is_held(world: &mut Counting) {
    assert_eq!(
        world.last_attempt(),
        &SignInAttempt::Held,
        "It was let through."
    );
}

// Let through and written down are one answer in the port, which has no way to say one without
// the other; the feature says them apart because the site it was written for could.
#[then(expr = "the attempt is written down")]
fn is_written_down(world: &mut Counting) {
    assert!(
        matches!(world.last_attempt(), SignInAttempt::Written(_)),
        "It was not written down."
    );
}

#[then(expr = "nothing of the attempt is written down")]
fn nothing_written_down(world: &mut Counting) {
    assert_eq!(
        world.last_attempt(),
        &SignInAttempt::Held,
        "It was written down."
    );
}

#[then(expr = "one of the two is held")]
fn one_of_two_held(world: &mut Counting) {
    let both = world
        .attempts
        .len()
        .checked_sub(2)
        .map(|from| &world.attempts[from..]);
    let both = both.expect("Two attempts were not made.");
    let held = both
        .iter()
        .filter(|made| **made == SignInAttempt::Held)
        .count();
    assert_eq!(held, 1, "Both attempts were answered the same.");
}
