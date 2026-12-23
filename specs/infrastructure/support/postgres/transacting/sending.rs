//! The world and the steps of the transaction behaviours' features, in
//! `support/postgres/transacting.rs`: the command sent and the query asked.

use croquetscores_domain::refused::Refused;
use cucumber::when;

use super::Transacting;
use super::examples::ExampleQuery;

/// Sends the example command, and keeps its answer or its failure.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; or where a handler panics while
/// it is sent, as `Mediator::send` says: a lock on what was seen has been poisoned, the handler
/// appends with no projection said, or the mediator is gone before the handler sends to it.
#[when(expr = "the example command is sent")]
async fn the_example_command_is_sent(world: &mut Transacting) {
    let mediator = world.mediator();
    let outcome = mediator.send(world.the_example_command()).await;
    world.settled(outcome);
}

/// Sends two example commands at the same time.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; where a handler panics while
/// they are sent, as `Mediator::send` says; or where either of them fails.
#[when(expr = "two example commands are sent at the same time")]
async fn two_commands(world: &mut Transacting) {
    let mediator = world.mediator();
    let (first, second) = tokio::join!(
        mediator.send(world.the_example_command()),
        mediator.send(world.the_example_command())
    );
    first.expect("sent");
    second.expect("sent");
}

/// Asks the example query, and keeps its answer or its failure.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; or where the handler panics
/// while it is asked, as `Mediator::query` says: a lock on what was seen has been poisoned.
#[when(expr = "the example query is asked")]
async fn the_example_query_is_asked(world: &mut Transacting) {
    let mediator = world.mediator();
    let outcome = mediator.query(ExampleQuery).await;
    world.settled(outcome);
}

/// Asks two example queries at the same time.
///
/// # Panics
///
/// Where there is no database yet, as `Transacting::mediator` says; where the handler panics while
/// they are asked, as `Mediator::query` says; or where either of them fails.
#[when(expr = "two example queries are asked at the same time")]
async fn two_queries(world: &mut Transacting) {
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.query(ExampleQuery), mediator.query(ExampleQuery));
    first.expect("asked");
    second.expect("asked");
}

/// Asks the unit of work for its connection with no request underway, and keeps what it was refused
/// with.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[when(expr = "the connection is asked for")]
async fn the_connection_is_asked_for(world: &mut Transacting) {
    world.ensure().await;
    world.asked = world.unit_of_work().connection().err().map(|failure| {
        failure
            .downcast_ref::<Refused>()
            .map_or_else(|| failure.to_string(), |refused| refused.code().to_owned())
    });
}
