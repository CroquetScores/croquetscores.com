//! The world and the steps of the transaction behaviours' features, in
//! `support/postgres/transacting.rs`: what came of it.

use croquetscores_domain::refused::Refused;
use cucumber::then;

use super::Transacting;
use super::examples::PlantedFailure;

/// Checks the request was answered `answer`.
///
/// # Panics
///
/// Where it failed, or was answered something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer is {string}")]
fn the_answer_is(world: &mut Transacting, answer: String) {
    assert!(world.failure.is_none(), "It failed: {:?}", world.failure);
    assert_eq!(world.answer.as_deref(), Some(answer.as_str()));
}

/// Checks sending failed with the failure planted in the handler, or in what it left to the end.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "sending it fails with the handler's own failure")]
#[then(expr = "sending it fails with the failure of what was left to the end")]
fn fails_with_the_handlers_failure(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    assert!(
        failure.downcast_ref::<PlantedFailure>().is_some(),
        "It failed with {failure:?}"
    );
}

/// Checks sending failed with the constraint the commit broke.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "sending it fails with the commit's own failure")]
fn fails_with_the_commits_failure(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    let constraint = failure
        .downcast_ref::<sqlx::Error>()
        .and_then(|database| database.as_database_error())
        .and_then(|database| database.constraint().map(str::to_owned));
    assert_eq!(
        constraint.as_deref(),
        Some("held_back_once"),
        "It failed with {failure:?}"
    );
}

/// Checks sending was refused with `code`.
///
/// # Panics
///
/// Where it did not fail, or was not refused with `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "sending it is refused with {string}")]
fn sending_is_refused_with(world: &mut Transacting, code: String) {
    let failure = world.failure.as_ref().expect("It was not refused.");
    assert_eq!(
        failure.downcast_ref::<Refused>().map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

/// Checks asking failed because the transaction is read-only.
///
/// # Panics
///
/// Where it did not fail, or failed with something else.
#[then(expr = "asking fails because the transaction is read-only")]
fn read_only(world: &mut Transacting) {
    let failure = world.failure.as_ref().expect("It did not fail.");
    let code = failure
        .downcast_ref::<sqlx::Error>()
        .and_then(|database| database.as_database_error())
        .and_then(|database| database.code().map(std::borrow::Cow::into_owned));
    // 25006 is read_only_sql_transaction.
    assert_eq!(code.as_deref(), Some("25006"), "It failed with {failure:?}");
}

/// Checks asking for the connection was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "asking is refused with {string}")]
fn asking_is_refused_with(world: &mut Transacting, code: String) {
    assert_eq!(world.asked.as_deref(), Some(code.as_str()));
}

/// Checks the other command's handler was not called.
///
/// # Panics
///
/// Where it was called, or a lock on what was seen has been poisoned by a panic while it was held.
#[then(expr = "the other command's handler has not been called")]
fn the_other_not_called(world: &mut Transacting) {
    assert!(!world.seen().other_called);
}

/// Checks the note `note` was kept.
///
/// # Panics
///
/// Where it was not, or the notes cannot be read, as `Transacting::notes` says.
#[then(expr = "the note {string} is there")]
async fn the_note_is_there(world: &mut Transacting, note: String) {
    let notes = world.notes().await;
    assert!(notes.contains(&note), "The notes are {notes:?}.");
}

/// Checks no note was kept.
///
/// # Panics
///
/// Where one was, or the notes cannot be read, as `Transacting::notes` says.
#[then(expr = "no notes are there")]
async fn no_notes(world: &mut Transacting) {
    assert_eq!(world.notes().await, Vec::<String>::new());
}

/// Checks the handler looked for the note and did not find it.
///
/// # Panics
///
/// Where it did not look, it found it, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler did not find the note")]
fn did_not_find(world: &mut Transacting) {
    assert_eq!(world.seen().handler_found_the_note, Some(false));
}

/// Checks the handler and the projection ran on the same connection.
///
/// # Panics
///
/// Where the projection did not run, they ran on different connections, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the handler and the projection ran on the same connection")]
fn handler_and_projection(world: &mut Transacting) {
    let seen = world.seen();
    assert!(
        seen.projection_connection.is_some(),
        "The projection did not run."
    );
    assert_eq!(
        seen.command_connections.first().copied(),
        seen.projection_connection
    );
}

/// Checks the query's handler and the reader ran on the same connection.
///
/// # Panics
///
/// Where the reader was not asked, they ran on different connections, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the handler and the reader ran on the same connection")]
fn handler_and_reader(world: &mut Transacting) {
    let seen = world.seen();
    assert!(
        seen.reader_connection.is_some(),
        "The reader was not asked."
    );
    assert_eq!(
        seen.query_connections.first().copied(),
        seen.reader_connection
    );
}

/// Checks the command and the query ran on the same connection.
///
/// # Panics
///
/// Where either did not run on a connection, they ran on different ones, or a lock on what was seen
/// has been poisoned by a panic while it was held.
#[then(expr = "the command and the query ran on the same connection")]
fn command_and_query(world: &mut Transacting) {
    let seen = world.seen();
    assert!(!seen.command_connections.is_empty() && !seen.query_connections.is_empty());
    assert_eq!(seen.command_connections[0], seen.query_connections[0]);
}

/// Checks the two commands ran on different connections.
///
/// # Panics
///
/// Where other than two commands ran on a connection, they ran on the same one, or a lock on what
/// was seen has been poisoned by a panic while it was held.
#[then(expr = "the two commands ran on different connections")]
fn two_commands_apart(world: &mut Transacting) {
    let seen = world.seen();
    assert_eq!(seen.command_connections.len(), 2);
    assert_ne!(seen.command_connections[0], seen.command_connections[1]);
}

/// Checks the two queries ran on different connections.
///
/// # Panics
///
/// Where other than two queries ran on a connection, they ran on the same one, or a lock on what
/// was seen has been poisoned by a panic while it was held.
#[then(expr = "the two queries ran on different connections")]
fn two_queries_apart(world: &mut Transacting) {
    let seen = world.seen();
    assert_eq!(seen.query_connections.len(), 2);
    assert_ne!(seen.query_connections[0], seen.query_connections[1]);
}

/// Checks the handler looked for a transaction and found none.
///
/// # Panics
///
/// Where it did not look, it found one, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler found nothing underway")]
fn found_nothing_underway(world: &mut Transacting) {
    assert_eq!(world.seen().found_underway, Some(false));
}

/// Checks the handler looked for a transaction and found one.
///
/// # Panics
///
/// Where it did not look, it found none, or a lock on what was seen has been poisoned by a panic
/// while it was held.
#[then(expr = "the handler found a transaction underway")]
pub(super) fn found_underway(world: &mut Transacting) {
    assert_eq!(world.seen().found_underway, Some(true));
}

/// Checks the query looked for the note and found it.
///
/// # Panics
///
/// Where it did not look, it did not find it, or a lock on what was seen has been poisoned by a
/// panic while it was held.
#[then(expr = "the query found the note")]
fn the_query_found(world: &mut Transacting) {
    assert_eq!(world.seen().query_found_the_note, Some(true));
}

/// Checks the query's second read did not find the note `note`.
///
/// # Panics
///
/// Where the query did not read the notes a second time, it found the note, or a lock on what was
/// seen has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the query did not find the note {string}")]
fn the_query_did_not_find(world: &mut Transacting, note: String) {
    // Read twice, or the scenario says nothing: a query that never got as far as its second read
    // never found anything either.
    let second = world
        .seen()
        .second_read
        .clone()
        .expect("The query did not read the notes a second time.");
    assert!(!second.contains(&note), "It found it.");
}

// Given back once the pool has taken it back, which it does a moment after the request lets go.
/// Checks every connection has been given back to the pool.
///
/// # Panics
///
/// Where there is no database yet, or a connection is still out after two seconds.
#[then(expr = "every connection has been given back")]
async fn every_connection_given_back(world: &mut Transacting) {
    let pool = world.database().pool();
    let mut out = 0;
    for _ in 0..200 {
        out = pool.size() as usize - pool.num_idle();
        if out == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(out, 0, "{out} connection(s) never came back.");
}

// Asked from outside, as everybody else would see it.
/// Checks no connection is left in a transaction.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached or does not answer, or a connection is
/// still in a transaction after two seconds.
#[then(expr = "no connection is left in a transaction")]
async fn none_left_in_a_transaction(world: &mut Transacting) {
    let mut outside = world.database().connect().await;
    let mut left = 0;
    for _ in 0..200 {
        left = sqlx::query_scalar::<_, i64>(
            "select count(*) from pg_stat_activity
              where datname = current_database() and pid <> pg_backend_pid()
                and state like 'idle in transaction%'",
        )
        .fetch_one(&mut outside)
        .await
        .expect("the connections");
        if left == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(left, 0, "{left} connection(s) were left in a transaction.");
}
