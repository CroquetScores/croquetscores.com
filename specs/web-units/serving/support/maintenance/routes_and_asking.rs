//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: the example routes, and
//! asking.

use crate::example_requests;
use axum::http::Method;
use cucumber::{given, when};
use example_requests::{ExampleCommandValidator, ExampleRange};

use super::{API_PATH, Maintained, PAGE_PATH, STATUS_PATH};

/// Registers the example command's validator with the application.
///
/// # Panics
///
/// Where the scenario has not built the application, or the example command already has a
/// validator.
#[given(expr = "a validator registered for the example command")]
fn a_validator_for_the_example_command(world: &mut Maintained) {
    world
        .built()
        .application()
        .validation
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

#[given(expr = "a handler registered for the example command")]
fn a_handler_for_the_example_command(world: &mut Maintained) {
    world.command_handled = true;
}

#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_example_api_route(world: &mut Maintained) {
    world.api_route = true;
}

#[given(expr = "an example page that reads from the database")]
fn an_example_page(world: &mut Maintained) {
    world.page = true;
}

#[given(expr = "the route for the status of database access")]
fn the_route_for_the_status(world: &mut Maintained) {
    world.status_route = true;
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut Maintained) {
    world.range = Some(ExampleRange::default());
}

/// Has the example range start at `start`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Maintained, start: i64) {
    world.range.as_mut().expect("No example range.").start = Some(start);
}

/// Has the example range end at `end`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut Maintained, end: i64) {
    world.range.as_mut().expect("No example range.").end = Some(end);
}

/// Sends the example range to the example API route, after the question mark.
///
/// # Panics
///
/// Where no example range has been given, or as `ask` does: where the scenario has not built the
/// application, the site has already been served, which an earlier request in the scenario does,
/// the database's address cannot be found, or the answer cannot be read as text.
#[when(expr = "the example range is sent to the example route")]
async fn the_example_range_is_sent(world: &mut Maintained) {
    let range = world.range.expect("No example range.");
    let mut asked = Vec::new();
    if let Some(start) = range.start {
        asked.push(format!("start={start}"));
    }
    if let Some(end) = range.end {
        asked.push(format!("end={end}"));
    }
    world
        .ask(Method::POST, format!("{API_PATH}?{}", asked.join("&")))
        .await;
}

/// Asks the site for the example page.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, the site has already been
/// served, which an earlier request in the scenario does, the database's address cannot be found,
/// or the answer cannot be read as text.
#[when(expr = "the example page is asked for")]
async fn the_example_page_is_asked_for(world: &mut Maintained) {
    world.ask(Method::GET, PAGE_PATH.to_owned()).await;
}

/// Asks the site for the route for the status of database access.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, the site has already been
/// served, which an earlier request in the scenario does, the database's address cannot be found,
/// or the answer cannot be read as text.
#[when(expr = "the route for the status of database access is asked for")]
async fn the_status_route_is_asked_for(world: &mut Maintained) {
    world.ask(Method::GET, STATUS_PATH.to_owned()).await;
}
