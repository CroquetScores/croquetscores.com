// The world and the steps of the handled requests' feature, which the Postgres record's is held to
// as well, adding steps of its own: so they are written in the same words, and each step is defined
// once, here. What stands behind "a record of handled requests" is for the infrastructure's steps to
// say (specs/rust/infrastructure/support/postgres_claiming.rs), since the feature is written for any
// record and these steps may name none. Included by the steps of both features.
use std::sync::Arc;

use croquetscores_application::failure::Failure;
use croquetscores_application::handled_requests::HandledRequests;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

#[derive(Debug, Default, World)]
pub struct Claiming {
    pub handled: Option<Opaque<Arc<dyn HandledRequests>>>,
    // Where a request's transaction is begun, which a claim is made in, as a request makes it.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    pub behind: Behind,
    moment: Option<ReadOnlyDate>,
    pub claimed: Option<bool>,
    was_handled: Option<bool>,
    both_claims: Option<(bool, bool)>,
}

impl Claiming {
    pub fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no record of handled requests.")
                .0,
        )
    }

    pub fn handled(&self) -> Arc<dyn HandledRequests> {
        Arc::clone(
            &self
                .handled
                .as_ref()
                .expect("There is no record of handled requests.")
                .0,
        )
    }

    pub fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    // Claimed as a request would claim it: inside the request's transaction, kept when it answers.
    async fn claim(&self, request: &str) -> bool {
        self.claim_at(request, self.moment()).await
    }

    pub async fn claim_at(&self, request: &str, at: ReadOnlyDate) -> bool {
        self.try_claim_at(request, at).await.expect("claimed")
    }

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

// The features write a moment as the old site's tests do, without the milliseconds.
pub fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Claiming, written: String) {
    world.moment = Some(moment(&written));
}

#[given(expr = "the request {string} has been claimed")]
#[given(expr = "the request {string} has been claimed again")]
async fn has_been_claimed(world: &mut Claiming, request: String) {
    world.claim(&request).await;
}

#[when(expr = "the request {string} is claimed")]
async fn is_claimed(world: &mut Claiming, request: String) {
    world.claimed = Some(world.claim(&request).await);
}

#[given(expr = "the request {string} is asked about")]
#[when(expr = "the request {string} is asked about")]
async fn is_asked_about(world: &mut Claiming, request: String) {
    world.was_handled = Some(world.ask(&request).await);
}

// Each in a transaction of its own, the second begun once the first has claimed and before the
// first is kept, so that the second meets the first's claim before it is anybody's to see: only a
// claim the record itself decides can tell the second it is too late.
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

#[then(expr = "it is claimed")]
fn it_is_claimed(world: &mut Claiming) {
    assert_eq!(world.claimed, Some(true), "It was not claimed.");
}

#[then(expr = "it is not claimed")]
fn it_is_not_claimed(world: &mut Claiming) {
    assert_eq!(world.claimed, Some(false), "It was claimed.");
}

#[then(expr = "it has been handled")]
fn it_has_been_handled(world: &mut Claiming) {
    assert_eq!(world.was_handled, Some(true));
}

#[then(expr = "it has not been handled")]
fn it_has_not_been_handled(world: &mut Claiming) {
    assert_eq!(world.was_handled, Some(false));
}

#[then(expr = "one of the two claims was refused")]
fn one_was_refused(world: &mut Claiming) {
    let (first, second) = world.both_claims.expect("Nothing was claimed twice.");
    assert!(first != second, "Both claims came back {first}.");
}
