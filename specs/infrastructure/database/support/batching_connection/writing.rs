//! The steps of `batching_connection.feature`, in `database/batching_connection.steps.rs`: writing.

use cucumber::when;

use super::{Batching, CHANGE_NAME, Doing, INSERT_NAME};

/// Adds `count` writes of a value each to the work, batching or not as `how` says.
///
/// # Panics
///
/// Where the scenario has already said the other of whether the work batches.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^(\d+) values are written (while batching|without batching)$")]
fn values_are_written(world: &mut Batching, count: u32, how: String) {
    for each in 1..=count {
        world.does(
            how == "while batching",
            Doing::Write(INSERT_NAME.to_owned(), vec![format!("value {each}").into()]),
        );
    }
}

/// Adds a write of the value `name` to the work, batching or not as `how` says.
///
/// # Panics
///
/// Where the scenario has already said the other of whether the work batches.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the value "([^"]*)" is written(?: again)? (while batching|without batching)$"#)]
fn the_value_is_written(world: &mut Batching, name: String, how: String) {
    world.does(
        how == "while batching",
        Doing::Write(INSERT_NAME.to_owned(), vec![name.into()]),
    );
}

/// Adds a write of the value `name` that answers with the place it was kept at.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the value {string} is written, answering with its place, while batching")]
fn written_answering_with_its_place(world: &mut Batching, name: String) {
    world.does(true, Doing::WriteAnsweringWithItsPlace(name));
}

/// Adds a change of the value `from` to `to` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the value {string} is changed to {string} while batching")]
fn the_value_is_changed(world: &mut Batching, from: String, to: String) {
    world.writes(CHANGE_NAME, vec![from.into(), to.into()]);
}

/// Adds a deletion of the value `name` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the value {string} is deleted while batching")]
fn the_value_is_deleted(world: &mut Batching, name: String) {
    world.writes(
        "delete from batched_values where name = $1",
        vec![name.into()],
    );
}

/// Adds a write of `name` as both the value's name and its text, naming one value twice.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the value {string} is written as both its name and its text while batching")]
fn written_as_both(world: &mut Batching, name: String) {
    world.writes(
        "insert into batched_values (name, text_value) values ($1, $1)",
        vec![name.into()],
    );
}

/// Adds a reading of the values to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the values are read while batching")]
fn the_values_are_read(world: &mut Batching) {
    world.does(true, Doing::Read);
}

/// Adds asking for the connection, without sending what was kept back, to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the connection is asked for without sending what was kept back")]
fn the_connection_is_asked_for(world: &mut Batching) {
    world.does(true, Doing::AskForTheConnection);
}

// The work goes on to be committed, so that what the batching sent, if it sent anything, is kept
// and can be seen.
/// Adds a failure to the work, which batches, and has the work go on without it.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the batching then fails, and the work goes on without it")]
fn the_batching_then_fails(world: &mut Batching) {
    world.does(true, Doing::Fail);
    world.goes_on = true;
}
