//! The world and the steps of the failed sign ins' feature. What stands behind "a record of failed
//! sign ins" is for the infrastructure's steps to say
//! (`specs/rust/infrastructure/support/postgres_failed_sign_ins.rs`), since the feature is written
//! for any record and these steps may name none.
use std::sync::Arc;

use croquetscores_application::failed_sign_ins::{FailedSignIns, MostAnHour, SignInAttempt};
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

/// The world of the failed sign ins' feature.
#[derive(Debug, Default, World)]
pub struct Counting {
    /// The record of failed sign ins the scenario asks.
    pub failed_sign_ins: Option<Opaque<Arc<dyn FailedSignIns>>>,
    /// Where a request's transaction is begun, which an attempt is counted in, as the sign in page
    /// counts it.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    /// What the infrastructure's steps stood up behind the record.
    pub behind: Behind,
    most_by_email_address: Option<u32>,
    most_by_ip_address: Option<u32>,
    moment: Option<ReadOnlyDate>,
    /// What came of each attempt the scenario made, in order.
    attempts: Vec<SignInAttempt>,
}

impl Counting {
    /// Where a request's transaction is begun, which an attempt is counted in.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up anything to begin a request's transaction with.
    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is nothing to begin a request's transaction with.")
                .0,
        )
    }

    /// The record of failed sign ins the scenario asks.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of failed sign ins.
    fn failed_sign_ins(&self) -> Arc<dyn FailedSignIns> {
        Arc::clone(
            &self
                .failed_sign_ins
                .as_ref()
                .expect("There is no record of failed sign ins.")
                .0,
        )
    }

    /// The most attempts let through an hour, as the scenario set them.
    ///
    /// # Panics
    ///
    /// Where the scenario has set no limit for an email address or none for an address.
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

    /// The moment the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no moment.
    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    /// Counted as the page counts it: inside a transaction of its own, kept when it answers.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of failed sign ins or anything to begin a transaction
    /// with, the scenario has set no limit for an email address or for an address, or counting
    /// fails.
    async fn attempt(&mut self, email_address: &str, ip_address: &str, at: ReadOnlyDate) {
        let failed_sign_ins = self.failed_sign_ins();
        let most_an_hour = self.most_an_hour();
        let mut made = None;
        self.transactions()
            .in_transaction(Box::pin(async {
                made = Some(
                    failed_sign_ins
                        .attempt(email_address, ip_address, at, most_an_hour)
                        .await?,
                );
                Ok(())
            }))
            .await
            .expect("counted");
        self.attempts.push(made.expect("counted"));
    }

    /// The last attempt the scenario made, which is the one it is asking about.
    ///
    /// # Panics
    ///
    /// Where no attempt has been made.
    fn last_attempt(&self) -> &SignInAttempt {
        self.attempts.last().expect("No attempt has been made.")
    }
}

/// The features write a moment as the old site's tests do, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment.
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

/// Names the moment the scenario is at.
///
/// # Panics
///
/// Where `written` is not a moment.
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Counting, written: String) {
    world.moment = Some(moment(&written));
}

// What has happened already --------------------------------------------------

/// Makes an attempt as `email_address` from `ip_address`, at the scenario's moment.
///
/// # Panics
///
/// Where the scenario has named no moment, or counting panics, as `Counting::attempt` says.
#[given(expr = "an attempt was made as {string} from {string}")]
async fn was_made(world: &mut Counting, email_address: String, ip_address: String) {
    let at = world.moment();
    world.attempt(&email_address, &ip_address, at).await;
}

/// Makes an attempt as `email_address` from `ip_address`, at `at`.
///
/// # Panics
///
/// Where `at` is not a moment, or counting panics, as `Counting::attempt` says.
#[given(expr = "an attempt was made as {string} from {string} at {string}")]
async fn was_made_at(world: &mut Counting, email_address: String, ip_address: String, at: String) {
    world
        .attempt(&email_address, &ip_address, moment(&at))
        .await;
}

/// Tells the record the last attempt worked.
///
/// # Panics
///
/// Where no attempt has been made, the last was not written down, nothing has stood up a record
/// of failed sign ins or anything to begin a transaction with, or telling it fails.
#[given(expr = "that attempt worked")]
async fn that_attempt_worked(world: &mut Counting) {
    let SignInAttempt::Written(written) = world.last_attempt().clone() else {
        panic!("That attempt was not written down.");
    };
    let failed_sign_ins = world.failed_sign_ins();
    world
        .transactions()
        .in_transaction(Box::pin(async {
            failed_sign_ins.it_worked(&written).await
        }))
        .await
        .expect("forgotten");
}

// Attempting -----------------------------------------------------------------

/// Makes an attempt as `email_address` from `ip_address`, at the scenario's moment.
///
/// # Panics
///
/// Where the scenario has named no moment, or counting panics, as `Counting::attempt` says.
#[when(expr = "an attempt is made as {string} from {string}")]
async fn is_made(world: &mut Counting, email_address: String, ip_address: String) {
    let at = world.moment();
    world.attempt(&email_address, &ip_address, at).await;
}

// Each in a transaction of its own, the second begun once the first has been counted and before the
// first is kept, so that the second meets the first's attempt before it is anybody's to see: only
// attempts counted one after another can tell the second there is no room left.
/// Makes two attempts at once as `email_address` from `ip_address`, at the scenario's moment.
///
/// # Panics
///
/// Where the scenario has named no moment or set no limit for an email address or for an
/// address, nothing has stood up a record of failed sign ins or anything to begin a transaction
/// with, or counting either fails.
#[when(expr = "two attempts are made at once as {string} from {string}")]
async fn two_at_once(world: &mut Counting, email_address: String, ip_address: String) {
    let failed_sign_ins = world.failed_sign_ins();
    let transactions = world.transactions();
    let (at, most_an_hour) = (world.moment(), world.most_an_hour());
    let counted = tokio::sync::Notify::new();
    let (mut first, mut second) = (None, None);
    let first_attempt = transactions.in_transaction(Box::pin(async {
        first = Some(
            failed_sign_ins
                .attempt(&email_address, &ip_address, at, most_an_hour)
                .await?,
        );
        counted.notify_one();
        // Held open a moment, so that the second is counted while this one is not yet kept.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        Ok(())
    }));
    let second_attempt = async {
        counted.notified().await;
        transactions
            .in_transaction(Box::pin(async {
                second = Some(
                    failed_sign_ins
                        .attempt(&email_address, &ip_address, at, most_an_hour)
                        .await?,
                );
                Ok(())
            }))
            .await
    };
    let (first_attempt, second_attempt) = tokio::join!(first_attempt, second_attempt);
    first_attempt.expect("counted");
    second_attempt.expect("counted");
    world.attempts.push(first.expect("counted"));
    world.attempts.push(second.expect("counted"));
}

// What came of it --------------------------------------------------------------

/// Checks the last attempt was let through.
///
/// # Panics
///
/// Where it was held, or no attempt has been made.
#[then(expr = "the attempt is let through")]
fn is_let_through(world: &mut Counting) {
    assert!(
        matches!(world.last_attempt(), SignInAttempt::Written(_)),
        "It was held."
    );
}

/// Checks the last attempt was held.
///
/// # Panics
///
/// Where it was let through, or no attempt has been made.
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
/// Checks the last attempt was written down.
///
/// # Panics
///
/// Where it was not, or no attempt has been made.
#[then(expr = "the attempt is written down")]
fn is_written_down(world: &mut Counting) {
    assert!(
        matches!(world.last_attempt(), SignInAttempt::Written(_)),
        "It was not written down."
    );
}

/// Checks nothing of the last attempt was written down.
///
/// # Panics
///
/// Where it was, or no attempt has been made.
#[then(expr = "nothing of the attempt is written down")]
fn nothing_written_down(world: &mut Counting) {
    assert_eq!(
        world.last_attempt(),
        &SignInAttempt::Held,
        "It was written down."
    );
}

/// Checks one of the last two attempts was held.
///
/// # Panics
///
/// Where both or neither were held, or fewer than two attempts were made.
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
