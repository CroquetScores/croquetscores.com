//! The steps of `batching_connection.feature`, in `database/batching_connection.steps.rs`: writing
//! a row that must be changed, and what came of it.

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use cucumber::{World, then, when};
use serde_json::json;

use super::{Batching, CHANGE_NAME, Doing};

/// Adds a change of the value `from` to `to`, expecting it to change one row, to the work, batching
/// or not as `how` says.
///
/// # Panics
///
/// Where the scenario has already said the other of whether the work batches.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the value "([^"]*)" is changed to "([^"]*)" expecting one row (while batching|without batching)$"#
)]
fn changed_expecting_one_row(world: &mut Batching, from: String, to: String, how: String) {
    world.does(
        how == "while batching",
        Doing::WriteToOneRow(CHANGE_NAME.to_owned(), vec![from.into(), to.into()]),
    );
}

/// Does the work, and checks its writes reached the database in `count` messages.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where the rows arrived in another number of messages.
#[then(regex = r"^(\d+) statements? (?:was|were) sent for them$")]
async fn statements_were_sent(world: &mut Batching, count: i64) {
    world.did_not_fail().await;
    let sent: i64 = sqlx::query_scalar("select count(distinct sent_at) from batched_values")
        .fetch_one(&world.database().pool())
        .await
        .expect("how many messages the rows arrived in");
    assert_eq!(sent, count);
}

/// Does the work, and checks the table holds `count` rows, whether the work failed or not.
///
/// # Panics
///
/// Where the scenario has not made its database or it cannot be read, or where it holds another
/// number of rows.
#[then(regex = r"^(\d+) values? (?:is|are) kept$")]
async fn values_are_kept(world: &mut Batching, count: i64) {
    assert_eq!(world.count_kept().await, count);
}

/// Does the work, and checks the table holds no row, whether the work failed or not.
///
/// # Panics
///
/// Where the scenario has not made its database or it cannot be read, or where it holds a row.
#[then(expr = "no value is kept")]
async fn no_value_is_kept(world: &mut Batching) {
    assert_eq!(world.count_kept().await, 0);
}

/// Does the work, and checks what its reading found is the one value `name`.
///
/// # Panics
///
/// Where the work failed or the scenario has not made its database, or where the reading found
/// anything else.
#[then(expr = "the values read are {string}")]
async fn the_values_read_are(world: &mut Batching, name: String) {
    world.did_not_fail().await;
    assert_eq!(world.read, vec![name]);
}

/// Does the work, and checks the write that answers with its place answered `place`.
///
/// # Panics
///
/// Where the work failed or the scenario has not made its database, or where another place, or
/// none, was answered.
#[then(expr = "the place answered is {int}")]
async fn the_place_answered_is(world: &mut Batching, place: i32) {
    world.did_not_fail().await;
    assert_eq!(world.place, Some(place));
}

/// Does the work, and checks the table holds the one value `name`.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where the table holds anything else.
#[then(expr = "the values kept are {string}")]
async fn the_values_kept_are(world: &mut Batching, name: String) {
    assert_eq!(world.names_kept().await, vec![name]);
}

/// Does the work, and checks the text kept is `text`.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another text, or none, is kept.
#[then(regex = r#"^the text kept is "(.*)"$"#)]
async fn the_text_kept_is(world: &mut Batching, text: String) {
    assert_eq!(world.kept::<Option<String>>("text_value").await, Some(text));
}

/// Does the work, and checks the text kept is the one with a line break.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another text, or none, is kept.
#[then(expr = "the text kept has a line break")]
async fn the_text_kept_has_a_line_break(world: &mut Batching) {
    assert_eq!(
        world.kept::<Option<String>>("text_value").await.as_deref(),
        Some("one\ntwo")
    );
}

/// Does the work, and checks no text is kept.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where a text is kept.
#[then(expr = "no text is kept")]
async fn no_text_is_kept(world: &mut Batching) {
    assert_eq!(world.kept::<Option<String>>("text_value").await, None);
}

/// Does the work, and checks the number kept is `number`.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another number, or none, is kept.
#[then(expr = "the number kept is {int}")]
async fn the_number_kept_is(world: &mut Batching, number: i32) {
    assert_eq!(
        world.kept::<Option<i32>>("number_value").await,
        Some(number)
    );
}

/// Does the work, and checks the moment kept is `moment`, written as an ISO string.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another moment is kept. Never otherwise in practice: what Postgres keeps is a moment.
#[then(expr = "the moment kept is {string}")]
async fn the_moment_kept_is(world: &mut Batching, moment: String) {
    let kept: i64 = world
        .kept("(extract(epoch from moment) * 1000)::bigint")
        .await;
    assert_eq!(
        ReadOnlyDate::from_millis(kept)
            .expect("a moment")
            .to_iso_string(),
        moment
    );
}

/// Does the work, and checks the list kept is the three numbers.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another list is kept.
#[then(expr = "the list kept is {int}, {int}, {int}")]
async fn the_list_kept_is(world: &mut Batching, one: i32, two: i32, three: i32) {
    assert_eq!(world.kept::<Vec<i32>>("list").await, vec![one, two, three]);
}

/// Does the work, and checks the list of text kept is the two texts.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another list is kept.
#[then(regex = r#"^the list of text kept is "(.*)" and "(.*)"$"#)]
async fn the_list_of_text_kept_is(world: &mut Batching, one: String, two: String) {
    assert_eq!(world.kept::<Vec<String>>("words").await, vec![one, two]);
}

/// Does the work, and checks the list of text kept is `text` alone.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another list is kept.
#[then(regex = r#"^the list of text kept is "([^"]*)"$"#)]
async fn the_list_of_one_text_kept_is(world: &mut Batching, text: String) {
    assert_eq!(world.kept::<Vec<String>>("words").await, vec![text]);
}

/// Does the work, and checks the object kept has only `part`, being the text `text`.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another object is kept.
#[then(expr = "the object kept has the part {string} being {string}")]
async fn the_object_kept_has_the_text(world: &mut Batching, part: String, text: String) {
    assert_eq!(
        world.kept::<serde_json::Value>("parts").await,
        json!({ part: text })
    );
}

/// Does the work, and checks the object kept has only `part`, being `value`.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database or it cannot be read, or
/// where another object is kept.
#[then(expr = "the object kept has the part {string} being {int}")]
async fn the_object_kept_has(world: &mut Batching, part: String, value: i64) {
    assert_eq!(
        world.kept::<serde_json::Value>("parts").await,
        json!({ part: value })
    );
}

/// Does the work, and checks it failed.
///
/// # Panics
///
/// Where the work did not fail, or where the scenario has not made its database.
#[then(expr = "the work failed")]
async fn the_work_failed(world: &mut Batching) {
    let _ = world.failure().await;
}

/// Does the work, and checks it did not fail.
///
/// # Panics
///
/// Where the work failed, or where the scenario has not made its database.
#[then(expr = "the work did not fail")]
async fn the_work_did_not_fail(world: &mut Batching) {
    world.did_not_fail().await;
}

/// Does the work, and checks it was refused with `code`.
///
/// # Panics
///
/// Where the work did not fail, failed with something other than a refusal or with another code, or
/// where the scenario has not made its database.
#[then(expr = "the work failed with {string}")]
async fn the_work_failed_with(world: &mut Batching, code: String) {
    let failure = world.failure().await;
    let refused = failure
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("It failed with {failure}."));
    assert_eq!(refused.code(), code);
}

/// Does the work, and checks it failed with the failure the write was given for finding no row.
///
/// # Panics
///
/// Where the work did not fail, failed with something other than that failure, or where the
/// scenario has not made its database.
#[then(expr = "the work failed as the write said it would")]
async fn failed_as_the_write_said(world: &mut Batching) {
    let failure = world.failure().await;
    let refused = failure
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("It failed with {failure}."));
    assert_eq!(refused.code(), "Scenario.NoRow");
}

/// Does the work, counting what it prepared once it has done everything else, and checks it
/// prepared `count` statements.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database, or where the work prepared
/// another number.
#[then(regex = r"^(\d+) statements? (?:was|were) prepared for them$")]
async fn statements_were_prepared(world: &mut Batching, count: i64) {
    world.counts_prepared = true;
    world.did_not_fail().await;
    assert_eq!(world.prepared, Some(count));
}

/// Does the work, counting what it prepared, and checks it prepared nothing.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database, or where the work prepared
/// anything.
#[then(expr = "no statement was prepared for them")]
async fn nothing_was_prepared(world: &mut Batching) {
    world.counts_prepared = true;
    world.did_not_fail().await;
    assert_eq!(world.prepared, Some(0));
}

/// Does the work, and checks nothing it prepared was left on its connection once its batching
/// ended, though something was prepared.
///
/// # Panics
///
/// Where the work failed, where the scenario has not made its database, or where the work
/// prepared nothing or left something prepared.
#[then(expr = "no statement prepared for them is left")]
async fn nothing_prepared_is_left(world: &mut Batching) {
    world.counts_prepared = true;
    world.did_not_fail().await;
    assert!(
        world.prepared.is_some_and(|prepared| prepared > 0),
        "The work prepared nothing, so nothing could have been left."
    );
    assert_eq!(world.left, Some(0));
}

/// Does the work, and checks what it failed with names `words`.
///
/// # Panics
///
/// Where the work did not fail, failed without naming `words`, or where the scenario has not made
/// its database.
#[then(expr = "the work failed naming {string}")]
async fn the_work_failed_naming(world: &mut Batching, words: String) {
    let said = world.failure().await.to_string();
    assert!(said.contains(&words), "It failed with {said}.");
}

/// What the runner carries out of these steps: `batching_connection.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/database/batching_connection.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = Batching::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| world.database.take()) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
