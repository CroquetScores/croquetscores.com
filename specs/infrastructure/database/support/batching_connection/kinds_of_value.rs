//! The steps of `batching_connection.feature`, in `database/batching_connection.steps.rs`: writing
//! one row's worth of each kind of value.

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::batching_connection::Value;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use cucumber::when;
use serde_json::json;
use std::str::FromStr;

use super::{Batching, Doing, INSERT_NAME};

// What is between the quotation marks is taken as it is written in the feature, a backslash
// included, and compared the same way.
/// Adds a write of `text` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(regex = r#"^the text "(.*)" is written while batching$"#)]
fn the_text_is_written(world: &mut Batching, text: String) {
    world.inserts("text_value", text.into());
}

/// Adds a write of a text with a line break in it to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the text with a line break is written while batching")]
fn text_with_a_line_break(world: &mut Batching) {
    world.inserts("text_value", "one\ntwo".into());
}

/// Adds a write of no text to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "no text is written while batching")]
fn no_text_is_written(world: &mut Batching) {
    world.inserts("text_value", Value::Null);
}

/// Adds a write of `number` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the number {int} is written while batching")]
fn the_number_is_written(world: &mut Batching, number: i64) {
    world.inserts("number_value", number.into());
}

/// Adds a write of the moment `moment` to the work, which batches.
///
/// # Panics
///
/// Where `moment` is not a moment written as an ISO string, or where the scenario has already said
/// the work does not batch.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the moment {string} is written while batching")]
fn the_moment_is_written(world: &mut Batching, moment: String) {
    world.inserts(
        "moment",
        ReadOnlyDate::from_str(&moment).expect("a moment").into(),
    );
}

/// Adds a write of the list of the three numbers to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the list {int}, {int}, {int} is written while batching")]
fn the_list_is_written(world: &mut Batching, one: i64, two: i64, three: i64) {
    world.inserts("list", vec![one, two, three].into());
}

/// Adds a write of the list of the two texts to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(regex = r#"^the list of text "(.*)" and "(.*)" is written while batching$"#)]
fn the_list_of_text_is_written(world: &mut Batching, one: String, two: String) {
    world.inserts("words", vec![one, two].into());
}

/// Adds a write of an object with `part` being `value` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the object with the part {string} being {int} is written while batching")]
fn the_object_is_written(world: &mut Batching, part: String, value: i64) {
    world.inserts("parts", json!({ part: value }).into());
}

// A null character, which Postgres keeps in no text, put between `before` and `after`.
fn with_a_null_character_between(before: &str, after: &str) -> String {
    format!("{before}\0{after}")
}

/// Adds a write of a text with a null character between `before` and `after` to the work, which
/// batches or not as the step says.
///
/// # Panics
///
/// Where the scenario has already said the other of whether the work batches.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^text with a null character between "([^"]*)" and "([^"]*)" is written (while batching|without batching)$"#
)]
fn text_with_a_null_character(world: &mut Batching, before: String, after: String, how: String) {
    world.does(
        how == "while batching",
        Doing::Write(
            "insert into batched_values (name, text_value) values ('v', $1)".to_owned(),
            vec![with_a_null_character_between(&before, &after).into()],
        ),
    );
}

/// Adds a write of an object with `part` being a text with a null character between `before` and
/// `after` to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    expr = "the object with the part {string} being text with a null character between {string} and {string} is written while batching"
)]
fn an_object_with_a_null_character(
    world: &mut Batching,
    part: String,
    before: String,
    after: String,
) {
    let text = with_a_null_character_between(&before, &after);
    world.inserts("parts", json!({ part: text }).into());
}

/// Adds a write of a list of one text, with a null character between `before` and `after`, to the
/// work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    expr = "a list of text with a null character between {string} and {string} is written while batching"
)]
fn a_list_with_a_null_character(world: &mut Batching, before: String, after: String) {
    world.inserts(
        "words",
        vec![with_a_null_character_between(&before, &after)].into(),
    );
}

/// Adds a write of `ten` less `less`, the minus against the place for the value, to the work, which
/// batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the number {int} less {int} is written while batching")]
fn a_number_less_another(world: &mut Batching, ten: i64, less: i64) {
    // Written with the minus straight against the place for the value.
    world.writes(
        &format!("insert into batched_values (name, number_value) values ('v', {ten}-$1)"),
        vec![less.into()],
    );
}

/// Adds a deletion of what holds the text, given a number for it, to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "the text {string} is deleted by the number {int} while batching")]
fn deleted_by_the_number(world: &mut Batching, _text: String, number: i64) {
    world.writes(
        "delete from batched_values where text_value = $1",
        vec![number.into()],
    );
}

/// Adds a write of `text` after a quotation holding a place for a value to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(
    expr = "the text {string} is written after a quotation holding a place for a value while batching"
)]
fn written_after_a_quotation(world: &mut Batching, text: String) {
    world.writes(
        "insert into batched_values (name, text_value)
         values ('v', 'costs $1' || $1) -- $2 is no place for a value",
        vec![text.into()],
    );
}

/// Adds a write of `text` after a quotation between dollar signs holding a place for a value to the
/// work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(
    expr = "the text {string} is written after a quotation between dollar signs holding a place for a value while batching"
)]
fn written_after_a_dollar_quotation(world: &mut Batching, text: String) {
    world.writes(
        "insert into batched_values (name, text_value) values ('v', $q1$costs $1$q1$ || $1)",
        vec![text.into()],
    );
}

/// Adds a write of `text` after a quotation holding a quotation mark and a place for a value to the
/// work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(
    expr = "the text {string} is written after a quotation holding a quotation mark and a place for a value while batching"
)]
fn written_after_a_doubled_mark(world: &mut Batching, text: String) {
    world.writes(
        "insert into batched_values (name, text_value) values ('v', 'it''s $1' || $1)",
        vec![text.into()],
    );
}

// Outside any transaction, so these are done as they are said, and not with the scenario's work.
/// Batches no work at all, outside any transaction.
///
/// # Panics
///
/// Where the scenario has not made its database.
#[when(expr = "work batches with nothing underway")]
async fn batches_with_nothing_underway(world: &mut Batching) {
    let unit_of_work = UnitOfWork::new(world.database().pool());
    world.ended = Some(unit_of_work.batching_writes(async || Ok(())).await);
}

/// Writes a value outside any transaction.
///
/// # Panics
///
/// Where the scenario has not made its database.
#[when(expr = "a value is written with nothing underway")]
async fn written_with_nothing_underway(world: &mut Batching) {
    let unit_of_work = UnitOfWork::new(world.database().pool());
    world.ended = Some(unit_of_work.write(INSERT_NAME, &["first".into()]).await);
}

/// Adds a write naming two values, given only one, to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "a write naming a second value is given one while batching")]
fn naming_a_second_value(world: &mut Batching) {
    world.writes(
        "insert into batched_values (name, text_value) values ($1, $2)",
        vec!["only one".into()],
    );
}

/// Adds a write to the column `column`, which the table does not have, to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a write naming a column there is not, {string}, is written while batching")]
fn naming_a_column_there_is_not(world: &mut Batching, column: String) {
    world.writes(
        &format!("insert into batched_values ({column}) values ($1)"),
        vec!["x".into()],
    );
}

/// Adds a write ending in a semicolon to the work, which batches.
///
/// # Panics
///
/// Where the scenario has already said the work does not batch.
#[when(expr = "a write that ends in a semicolon is written while batching")]
fn ends_in_a_semicolon(world: &mut Batching) {
    world.writes("delete from batched_values where name = 'nobody';", vec![]);
}
