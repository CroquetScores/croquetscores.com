// The world and the steps of the handled requests' feature and the Postgres record's, which is held
// to every scenario of the first and adds its own: so they are written in the same words, and each
// step is defined once, here. What stands behind "a record of handled requests" is the one kept in
// Postgres. Included by the steps of both features.
use std::sync::Arc;

use croquetscores_application::handled_requests::HandledRequests;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};

use crate::database;

#[derive(Debug, Default, World)]
pub struct Claiming {
    pub database: Option<database::ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    handled: Option<PostgresHandledRequests>,
    moment: Option<ReadOnlyDate>,
    claimed: Option<bool>,
    was_handled: Option<bool>,
    both_claims: Option<(bool, bool)>,
    // The request a scenario has said is claiming, until it says how that request ends.
    claiming: Option<String>,
    // The code a claim was refused with, for the claims a scenario expects may be.
    refusal: Option<String>,
}

impl Claiming {
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(
            self.unit_of_work
                .as_ref()
                .expect("There is no record of handled requests."),
        )
    }

    fn handled(&self) -> &PostgresHandledRequests {
        self.handled
            .as_ref()
            .expect("There is no record of handled requests.")
    }

    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    // Claimed as a request would claim it: inside the request's transaction, kept when it answers.
    async fn claim(&self, request: &str) -> bool {
        self.claim_at(request, self.moment()).await
    }

    async fn claim_at(&self, request: &str, at: ReadOnlyDate) -> bool {
        self.try_claim_at(request, at).await.expect("claimed")
    }

    async fn try_claim_at(
        &self,
        request: &str,
        at: ReadOnlyDate,
    ) -> Result<bool, croquetscores_application::failure::Failure> {
        let handled = self.handled();
        self.unit_of_work()
            .in_transaction(|| handled.claim(request, at))
            .await
    }

    async fn ask(&self, request: &str) -> bool {
        let handled = self.handled();
        self.unit_of_work()
            .in_transaction(|| handled.was_handled(request, self.moment()))
            .await
            .expect("asked")
    }
}

#[given(expr = "a record of handled requests")]
#[given(expr = "a record of handled requests kept in Postgres")]
async fn a_record(world: &mut Claiming) {
    let database = database::ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.handled = Some(PostgresHandledRequests::new(Arc::clone(&unit_of_work)));
    world.unit_of_work = Some(unit_of_work);
    world.database = Some(database);
}

// The features write a moment as the old site's tests do, without the milliseconds.
fn moment(written: &str) -> ReadOnlyDate {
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
// claim the database itself decides, by its key, can tell the second it is too late.
#[when(expr = "the request {string} is claimed twice at once")]
async fn claimed_twice_at_once(world: &mut Claiming, request: String) {
    let at = world.moment();
    let handled = world.handled();
    let unit_of_work = world.unit_of_work();
    let claimed = tokio::sync::Notify::new();
    let first = unit_of_work.in_transaction(|| async {
        let won = handled.claim(&request, at).await?;
        claimed.notify_one();
        // Held open a moment, so that the second's claim is made while this one is not yet kept.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        Ok(won)
    });
    let second = async {
        claimed.notified().await;
        unit_of_work
            .in_transaction(|| handled.claim(&request, at))
            .await
    };
    let (first, second) = tokio::join!(first, second);
    world.both_claims = Some((first.expect("claimed"), second.expect("claimed")));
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

// What keeping them in Postgres adds ---------------------------------------

/// The failure a request is made to give after it has claimed.
#[derive(Debug)]
struct FailedAfterClaiming;

impl std::fmt::Display for FailedAfterClaiming {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the request failed after claiming")
    }
}

impl std::error::Error for FailedAfterClaiming {}

// The claim is made, and the request goes on, until the scenario says how it ends.
#[given(expr = "the request {string} was claimed by a request")]
fn claimed_by_a_request(world: &mut Claiming, request: String) {
    world.claiming = Some(request);
}

#[given(expr = "that request failed")]
async fn that_request_failed(world: &mut Claiming) {
    let request = world
        .claiming
        .take()
        .expect("No request has claimed anything.");
    let at = world.moment();
    let handled = world.handled();
    let outcome = world
        .unit_of_work()
        .in_transaction(|| async {
            handled.claim(&request, at).await?;
            Err::<(), _>(
                Box::new(FailedAfterClaiming) as croquetscores_application::failure::Failure
            )
        })
        .await;
    assert!(outcome.is_err(), "The request did not fail.");
}

#[given(expr = "the request {string} was claimed at {string}")]
async fn claimed_at(world: &mut Claiming, request: String, at: String) {
    world.claim_at(&request, moment(&at)).await;
}

#[when(expr = "the request {string} is claimed as asked for at {string}")]
async fn claimed_as_asked_for_at(world: &mut Claiming, request: String, at: String) {
    match world.try_claim_at(&request, moment(&at)).await {
        Ok(claimed) => world.claimed = Some(claimed),
        Err(failure) => {
            let refused = failure.downcast_ref::<croquetscores_domain::refused::Refused>();
            let code = refused
                .unwrap_or_else(|| panic!("It failed: {failure}"))
                .code();
            world.refusal = Some(code.to_owned());
        }
    }
}

// Asked of the table on a connection of its own, as anybody else would see it, rather than through
// the record, whose asking is what the scenarios of the record are about.
async fn remembered(world: &Claiming, request: &str) -> bool {
    let database = world.database.as_ref().expect("There is no database.");
    sqlx::query("select 1 from handled_requests where request_id = $1")
        .bind(request)
        .fetch_optional(&mut database.connect().await)
        .await
        .expect("the handled requests")
        .is_some()
}

#[then(expr = "{string} is no longer remembered")]
async fn no_longer_remembered(world: &mut Claiming, request: String) {
    assert!(
        !remembered(world, &request).await,
        "It is still remembered."
    );
}

#[then(expr = "{string} is still remembered")]
async fn still_remembered(world: &mut Claiming, request: String) {
    assert!(
        remembered(world, &request).await,
        "It is no longer remembered."
    );
}

#[then(expr = "claiming it is refused with {string}")]
fn claiming_it_is_refused_with(world: &mut Claiming, code: String) {
    assert_eq!(
        world.refusal.as_deref(),
        Some(code.as_str()),
        "It was not refused."
    );
}
