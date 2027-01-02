//! The world and the steps of the transaction behaviours' features, in
//! `support/postgres/transacting.rs`: putting it together, and the handlers a scenario says the
//! command and the query have.

use cucumber::given;

use super::Transacting;
use super::examples::{Action, QueryPlan};

/// Has the mediator's commands run in a transaction, over the scenario's database.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[given(expr = "a mediator whose commands run in a transaction")]
#[given(expr = "the mediator's commands run in a transaction")]
pub(super) async fn commands_in_a_transaction(world: &mut Transacting) {
    world.ensure().await;
    world.commands_in_a_transaction = true;
}

/// Has the mediator's queries run in a read-only transaction, over the scenario's database.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `Transacting::ensure` says.
#[given(expr = "a mediator whose queries run in a read-only transaction")]
pub(super) async fn queries_read_only(world: &mut Transacting) {
    world.ensure().await;
    world.queries_read_only = true;
}

/// Makes the table the notes are kept in.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached, or it does not make the table.
#[given(expr = "a place to keep notes")]
async fn a_place_to_keep_notes(world: &mut Transacting) {
    sqlx::raw_sql("create table notes (note text not null)")
        .execute(&mut world.database().connect().await)
        .await
        .expect("the notes table");
}

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut Transacting) {
    world.command_actions = Some(Vec::new());
}

#[given(expr = "a handler registered for the example command that answers {string}")]
fn a_command_handler_answering(world: &mut Transacting, answer: String) {
    world.command_actions = Some(Vec::new());
    world.command_answer = Some(answer);
}

#[given(expr = "a handler registered for the example command that fails")]
fn a_failing_command_handler(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::Fail]);
}

#[given(expr = "a handler registered for the example command that writes the note {string}")]
fn a_command_handler_writing(world: &mut Transacting, note: String) {
    world.command_actions = Some(vec![Action::WriteNote(note)]);
}

#[given(expr = "a handler registered for the example command that looks for a transaction")]
fn a_command_handler_looking(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::LookForATransaction]);
}

#[given(expr = "a handler registered for the example command that sends the other command")]
fn a_command_handler_sending(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::SendTheOther]);
}

#[given(
    expr = "a handler registered for the example command that waits until both commands have a connection"
)]
fn a_command_handler_waiting(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::WaitForBoth]);
}

#[given(expr = "a handler registered for the example command that asks the example query")]
fn a_command_handler_asking(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::AskTheQuery]);
}

#[given(expr = "a handler registered for the example command that leaves its connection held")]
fn a_command_handler_leaving_its_connection_held(world: &mut Transacting) {
    world.command_actions = Some(vec![Action::LeaveTheConnectionHeld]);
}

#[given(expr = "a handler registered for the other command")]
fn the_other_command_handler(world: &mut Transacting) {
    world.other_command = true;
}

/// Has the example command's handler fail once it has done what it was said to do so far.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler fails after writing the note")]
#[given(expr = "the handler fails once the projection has run")]
#[given(expr = "the command's handler fails once the query has answered")]
#[given(expr = "the handler fails after leaving its connection held")]
fn the_handler_fails_then(world: &mut Transacting) {
    world.actions().push(Action::Fail);
}

/// Has the example command's handler look for the note on another connection.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler looks for the note on another connection before it answers")]
fn looks_on_another_connection(world: &mut Transacting) {
    world.actions().push(Action::LookOnAnotherConnection);
}

/// Has the example command's handler look for the note on the connection it runs on.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler looks for the note on its own connection before it answers")]
fn looks_on_its_own_connection(world: &mut Transacting) {
    world.actions().push(Action::LookOnItsOwnConnection);
}

/// Has the example command's handler leave `note` to be written at the end.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler leaves the note {string} to be written at the end")]
fn leaves_a_note_to_the_end(world: &mut Transacting, note: String) {
    world.actions().push(Action::LeaveToTheEnd(note));
}

/// Has the example command's handler leave work to the end that fails.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler leaves work to the end that fails")]
fn leaves_what_fails_to_the_end(world: &mut Transacting) {
    world.actions().push(Action::LeaveWhatFailsToTheEnd);
}

/// Has the example command's handler append an event, which a projection writing `note` is given.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "an example projection that writes the note {string}")]
fn an_example_projection(world: &mut Transacting, note: String) {
    world.projection = Some(note);
    world.actions().push(Action::Append);
}

/// Has the example command's handler send the other command.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the handler sends the other command once it has written the note")]
fn sends_the_other_then(world: &mut Transacting) {
    world.actions().push(Action::SendTheOther);
}

/// Has the example command's handler ask the example query.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the command's handler asks the example query once it has written the note")]
fn asks_the_query_then(world: &mut Transacting) {
    world.actions().push(Action::AskTheQuery);
}

/// Has the example command's handler write the note `note`.
///
/// # Panics
///
/// Where no handler is registered for the example command, as `Transacting::actions` says.
#[given(expr = "the command's handler writes the note {string} once the query has answered")]
fn writes_then(world: &mut Transacting, note: String) {
    world.actions().push(Action::WriteNote(note));
}

#[given(expr = "the example command runs its own transactions")]
pub(super) fn runs_its_own(world: &mut Transacting) {
    world.runs_its_own = true;
}

#[given(expr = "the other command runs its own transactions")]
fn the_other_runs_its_own(world: &mut Transacting) {
    world.other_runs_its_own = true;
}

/// Makes a table with a constraint checked only at the commit, and has the command break it.
///
/// # Panics
///
/// Where there is no database yet, it cannot be reached, or it does not make the table.
#[given(expr = "the commit will fail")]
async fn the_commit_will_fail(world: &mut Transacting) {
    sqlx::raw_sql(
        "create table held_back (
           id int,
           constraint held_back_once unique (id) deferrable initially deferred
         )",
    )
    .execute(&mut world.database().connect().await)
    .await
    .expect("a table to break");
    world.commit_fails = true;
}

#[given(expr = "the rollback will fail")]
fn the_rollback_will_fail(world: &mut Transacting) {
    world.rollback_fails = true;
}

#[given(expr = "a handler registered for the example query that answers {string}")]
fn a_query_handler_answering(world: &mut Transacting, answer: String) {
    world.query_plan = Some(QueryPlan {
        answer,
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that fails")]
fn a_failing_query_handler(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        fails: true,
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that looks for the note")]
fn a_query_handler_looking(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        looks_for_the_note: true,
        answer: "found".to_owned(),
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that reads the notes twice")]
fn a_query_handler_reading_twice(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        reads_twice: true,
        answer: "read".to_owned(),
        ..QueryPlan::default()
    });
}

#[given(expr = "a handler registered for the example query that writes the note {string}")]
fn a_query_handler_writing(world: &mut Transacting, note: String) {
    world.query_plan = Some(QueryPlan {
        writes: Some(note),
        ..QueryPlan::default()
    });
}

#[given(
    expr = "a handler registered for the example query that waits until both queries have a connection"
)]
fn a_query_handler_waiting(world: &mut Transacting) {
    world.query_plan = Some(QueryPlan {
        waits_for_both: true,
        answer: "found".to_owned(),
        ..QueryPlan::default()
    });
}

/// Has the example query's handler ask a reader.
///
/// # Panics
///
/// Where no handler is registered for the example query, as `Transacting::query_plan` says.
#[given(expr = "an example reader the handler asks")]
fn a_reader(world: &mut Transacting) {
    world.query_plan().asks_a_reader = true;
}

#[given(expr = "the note {string} is written on another connection between the two reads")]
fn written_between_the_reads(world: &mut Transacting, note: String) {
    world.between_reads = Some(note);
}
