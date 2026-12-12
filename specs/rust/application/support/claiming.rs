//! The world and the steps of the handled requests' feature, which the Postgres record's is held to
//! as well, adding steps of its own: so they are written in the same words, and each step is
//! defined once, here. What stands behind "a record of handled requests" is for the
//! infrastructure's steps to say (`specs/rust/infrastructure/support/postgres_claiming.rs`), since
//! the feature is written for any record and these steps may name none. Included by the steps of
//! both features.
use std::sync::Arc;

use croquetscores_application::failure::Failure;
use croquetscores_application::handled_requests::HandledRequests;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

/// The world of the handled requests' features.
#[derive(Debug, Default, World)]
pub struct Claiming {
    /// The record of handled requests the scenario asks.
    pub handled: Option<Opaque<Arc<dyn HandledRequests>>>,
    /// Where a request's transaction is begun, which a claim is made in, as a request makes it.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    /// What the infrastructure's steps stood up behind the record.
    pub behind: Behind,
    moment: Option<ReadOnlyDate>,
    /// Whether the last claim was claimed.
    pub claimed: Option<bool>,
    was_handled: Option<bool>,
    both_claims: Option<(bool, bool)>,
}

impl Claiming {
    /// Where a request's transaction is begun, which a claim is made in.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of handled requests.
    pub fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no record of handled requests.")
                .0,
        )
    }

    /// The record of handled requests the scenario asks.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of handled requests.
    pub fn handled(&self) -> Arc<dyn HandledRequests> {
        Arc::clone(
            &self
                .handled
                .as_ref()
                .expect("There is no record of handled requests.")
                .0,
        )
    }

    /// The moment the scenario named.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no moment.
    pub fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    /// Claimed as a request would claim it: inside the request's transaction, kept when it answers.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no moment, nothing has stood up a record of handled requests,
    /// or claiming fails.
    async fn claim(&self, request: &str) -> bool {
        self.claim_at(request, self.moment()).await
    }

    /// Claims `request` at `at`, as a request would claim it.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of handled requests, or claiming fails.
    pub async fn claim_at(&self, request: &str, at: ReadOnlyDate) -> bool {
        self.try_claim_at(request, at).await.expect("claimed")
    }

    /// Claims `request` at `at`, as a request would claim it, or what claiming failed with.
    ///
    /// # Errors
    ///
    /// Whatever claiming, or the transaction it is made in, fails with.
    ///
    /// # Panics
    ///
    /// Where nothing has stood up a record of handled requests.
    pub async fn try_claim_at(&self, request: &str, at: ReadOnlyDate) -> Result<bool, Failure> {
        let handled = self.handled();
        let mut claimed = false;
        self.transactions()
            .in_transaction(Box::pin(async {
                claimed = handled.claim(request, at).await?;
                Ok(())
            }))
            .await?;
        Ok(claimed)
    }

    /// Asks whether `request` has been handled, inside a transaction of its own.
    ///
    /// # Panics
    ///
    /// Where the scenario has named no moment, nothing has stood up a record of handled requests,
    /// or asking fails.
    async fn ask(&self, request: &str) -> bool {
        let handled = self.handled();
        let mut asked = false;
        self.transactions()
            .in_transaction(Box::pin(async {
                asked = handled.was_handled(request, self.moment()).await?;
                Ok(())
            }))
            .await
            .expect("asked");
        asked
    }
}

/// The features write a moment as the old site's tests do, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment.
pub fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

/// Names the moment the scenario is at.
///
/// # Panics
///
/// Where `written` is not a moment.
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Claiming, written: String) {
    world.moment = Some(moment(&written));
}

/// Claims `request`, as a request would claim it.
///
/// # Panics
///
/// Where the scenario has named no moment, nothing has stood up a record of handled requests, or
/// claiming fails.
#[given(expr = "the request {string} has been claimed")]
#[given(expr = "the request {string} has been claimed again")]
async fn has_been_claimed(world: &mut Claiming, request: String) {
    world.claim(&request).await;
}

/// Claims `request`, as a request would claim it, and keeps whether it was claimed.
///
/// # Panics
///
/// Where the scenario has named no moment, nothing has stood up a record of handled requests, or
/// claiming fails.
#[when(expr = "the request {string} is claimed")]
async fn is_claimed(world: &mut Claiming, request: String) {
    world.claimed = Some(world.claim(&request).await);
}

/// Asks whether `request` has been handled.
///
/// # Panics
///
/// Where the scenario has named no moment, nothing has stood up a record of handled requests, or
/// asking fails.
#[given(expr = "the request {string} is asked about")]
#[when(expr = "the request {string} is asked about")]
async fn is_asked_about(world: &mut Claiming, request: String) {
    world.was_handled = Some(world.ask(&request).await);
}

// Each in a transaction of its own, the second begun once the first has claimed and before the
// first is kept, so that the second meets the first's claim before it is anybody's to see: only a
// claim the record itself decides can tell the second it is too late.
/// Claims `request` twice at once, and keeps whether each was claimed.
///
/// # Panics
///
/// Where the scenario has named no moment, nothing has stood up a record of handled requests, or
/// either claim fails.
#[when(expr = "the request {string} is claimed twice at once")]
async fn claimed_twice_at_once(world: &mut Claiming, request: String) {
    let at = world.moment();
    let handled = world.handled();
    let transactions = world.transactions();
    let claimed = tokio::sync::Notify::new();
    let (mut first_won, mut second_won) = (false, false);
    let first = transactions.in_transaction(Box::pin(async {
        first_won = handled.claim(&request, at).await?;
        claimed.notify_one();
        // Held open a moment, so that the second's claim is made while this one is not yet kept.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        Ok(())
    }));
    let second = async {
        claimed.notified().await;
        transactions
            .in_transaction(Box::pin(async {
                second_won = handled.claim(&request, at).await?;
                Ok(())
            }))
            .await
    };
    let (first, second) = tokio::join!(first, second);
    first.expect("claimed");
    second.expect("claimed");
    world.both_claims = Some((first_won, second_won));
}

/// Checks the request was claimed.
///
/// # Panics
///
/// Where it was not, or nothing has been claimed.
#[then(expr = "it is claimed")]
fn it_is_claimed(world: &mut Claiming) {
    assert_eq!(world.claimed, Some(true), "It was not claimed.");
}

/// Checks the request was not claimed.
///
/// # Panics
///
/// Where it was, or nothing has been claimed.
#[then(expr = "it is not claimed")]
fn it_is_not_claimed(world: &mut Claiming) {
    assert_eq!(world.claimed, Some(false), "It was claimed.");
}

/// Checks the request has been handled.
///
/// # Panics
///
/// Where it has not, or nothing has been asked.
#[then(expr = "it has been handled")]
fn it_has_been_handled(world: &mut Claiming) {
    assert_eq!(world.was_handled, Some(true));
}

/// Checks the request has not been handled.
///
/// # Panics
///
/// Where it has, or nothing has been asked.
#[then(expr = "it has not been handled")]
fn it_has_not_been_handled(world: &mut Claiming) {
    assert_eq!(world.was_handled, Some(false));
}

/// Checks one of the two claims made at once was refused.
///
/// # Panics
///
/// Where both were claimed or both refused, or nothing was claimed twice.
#[then(expr = "one of the two claims was refused")]
fn one_was_refused(world: &mut Claiming) {
    let (first, second) = world.both_claims.expect("Nothing was claimed twice.");
    assert!(first != second, "Both claims came back {first}.");
}
