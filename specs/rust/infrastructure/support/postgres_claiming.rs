// What stands behind the handled requests' feature and the Postgres record's, and the steps the
// second adds to the first: "a record of handled requests" is the one kept in Postgres, on a
// database of the scenario's own. The world and the steps every record is held to are the
// application's (specs/rust/application/support/claiming.rs). Included by the steps of both
// features.
use std::sync::Arc;

use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{given, then, when};

use crate::claiming::{Claiming, moment};
use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;

// What the infrastructure stood up behind the world, besides the record: the database it is kept
// in; and what the Postgres record's own scenarios carry from one step to the next.
pub struct Kept {
    pub database: Option<ScenarioDatabase>,
    // What the record is kept through, for a record made again over the same database.
    unit_of_work: Option<Arc<UnitOfWork>>,
    // The request a scenario has said is claiming, until it says how that request ends.
    claiming: Option<String>,
    // The code a claim was refused with, for the claims a scenario expects may be.
    refusal: Option<String>,
}

/// What is kept of the record in Postgres, behind the world.
///
/// # Panics
///
/// Where no record kept in Postgres has been stood up behind the world yet.
fn kept(world: &mut Claiming) -> &mut Kept {
    world.behind.get_mut::<Kept>()
}

#[given(expr = "a record of handled requests")]
#[given(expr = "a record of handled requests kept in Postgres")]
async fn a_record(world: &mut Claiming) {
    // Once a scenario, however the feature says it, so that a database stood up is always the one
    // dropped when it is over.
    if world.behind.0.is_some() {
        return;
    }
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.handled = Some(Opaque(Arc::new(PostgresHandledRequests::new(Arc::clone(
        &unit_of_work,
    )))));
    world.transactions = Some(Opaque(Arc::clone(&unit_of_work) as _));
    world.behind.put(Kept {
        database: Some(database),
        unit_of_work: Some(unit_of_work),
        claiming: None,
        refusal: None,
    });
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

// The record made again, for a site whose clock has been set to `at`: as far ahead of the machine's
// as `at` is when the step is taken, as setting the clock leaves it.
#[given(expr = "the site's clock has been set to {string}")]
fn the_sites_clock_has_been_set_to(world: &mut Claiming, at: String) {
    let machine = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a machine clock after 1970")
            .as_millis(),
    )
    .expect("a machine clock before the year 292 million");
    let set_ahead = moment(&at).to_millis() - machine;
    let unit_of_work = kept(world)
        .unit_of_work
        .clone()
        .expect("There is no record of handled requests.");
    world.handled = Some(Opaque(Arc::new(
        PostgresHandledRequests::with_clock_set_ahead(unit_of_work, Arc::new(move || set_ahead)),
    )));
}

// The claim is made, and the request goes on, until the scenario says how it ends.
#[given(expr = "the request {string} was claimed by a request")]
fn claimed_by_a_request(world: &mut Claiming, request: String) {
    kept(world).claiming = Some(request);
}

#[given(expr = "that request failed")]
async fn that_request_failed(world: &mut Claiming) {
    let request = kept(world)
        .claiming
        .take()
        .expect("No request has claimed anything.");
    let at = world.moment();
    let handled = world.handled();
    let outcome = world
        .transactions()
        .in_transaction(Box::pin(async {
            handled.claim(&request, at).await?;
            Err(Box::new(FailedAfterClaiming) as Failure)
        }))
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
            let refused = failure.downcast_ref::<Refused>();
            let code = refused
                .unwrap_or_else(|| panic!("It failed: {failure}"))
                .code();
            kept(world).refusal = Some(code.to_owned());
        }
    }
}

// Asked of the table on a connection of its own, as anybody else would see it, rather than through
// the record, whose asking is what the scenarios of the record are about.
/// Whether the table of handled requests holds `request`.
///
/// # Panics
///
/// Where no record kept in Postgres has been stood up behind the world, it has no database, or the
/// database cannot be reached or does not take the query.
async fn remembered(world: &Claiming, request: &str) -> bool {
    let database = world
        .behind
        .get::<Kept>()
        .database
        .as_ref()
        .expect("There is no database.");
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
        kept(world).refusal.as_deref(),
        Some(code.as_str()),
        "It was not refused."
    );
}
