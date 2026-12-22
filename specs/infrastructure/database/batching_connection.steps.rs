//! The steps of `batching_connection.feature`, carried out against a unit of work on a database of
//! the scenario's own. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (AI.md section 1).
//!
//! Each scenario says what its work does, one step at a time, and the work is done once, inside one
//! transaction, the first time a step asks what came of it. Whether it batches is said by the steps
//! that write, and a scenario that says both is a mistake.
// The step that deletes by the number ignores the text it is given, and cucumber's attribute hands
// every captured argument on by its name in code of its own beside the step, out of reach of an
// allow on the step.
#![expect(
    clippy::used_underscore_binding,
    reason = "cucumber hands on by name an argument a step ignores"
)]
use crate::database;

use std::str::FromStr;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::batching_connection::Value;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use serde_json::json;

const INSERT_NAME: &str = "insert into batched_values (name) values ($1)";
const CHANGE_NAME: &str = "update batched_values set name = $2 where name = $1";

// The statements prepared on the work's connection by a statement of their own, which is how the
// batching prepares what it keeps back. The driver prepares what it is asked through the protocol,
// which this leaves out.
const PREPARED: &str = "select count(*) from pg_prepared_statements where from_sql";

/// One thing the work does.
#[derive(Debug, Clone)]
enum Doing {
    Write(String, Vec<Value>),
    WriteToOneRow(String, Vec<Value>),
    WriteAnsweringWithItsPlace(String),
    Read,
    AskForTheConnection,
    Fail,
}

#[derive(Default, World)]
struct Batching {
    database: Option<ScenarioDatabase>,
    doing: Vec<Doing>,
    /// Whether the work batches its writes, once the scenario has said.
    batches: Option<bool>,
    /// Whether the work goes on to be committed where its batching failed.
    goes_on: bool,
    /// How the work ended, once it has been done.
    ended: Option<Result<(), Failure>>,
    read: Vec<String>,
    place: Option<i32>,
    /// Whether the work counts what it prepared, once it has done everything else, and what was
    /// left prepared once its batching ended.
    counts_prepared: bool,
    prepared: Option<i64>,
    left: Option<i64>,
}

impl std::fmt::Debug for Batching {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Batching").finish_non_exhaustive()
    }
}

fn no_row() -> Failure {
    Box::new(Refused::new("Scenario.NoRow", "There was no row."))
}

fn work_failed() -> Failure {
    Box::new(Refused::new(
        "Scenario.WorkFailed",
        "The work failed, as the scenario said it would.",
    ))
}

impl Batching {
    /// The scenario's database.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made its database.
    fn database(&self) -> &ScenarioDatabase {
        self.database
            .as_ref()
            .expect("This scenario has nothing to write to.")
    }

    /// Adds `doing` to the work, which batches its writes or not as `batching` says.
    ///
    /// # Panics
    ///
    /// Where the scenario has already said the other of whether the work batches.
    fn does(&mut self, batching: bool, doing: Doing) {
        assert!(
            self.batches.is_none_or(|said| said == batching),
            "A scenario says whether the work batches once."
        );
        self.batches = Some(batching);
        self.doing.push(doing);
    }

    /// Adds a write of `sql` with `values` to the work, which batches its writes.
    ///
    /// # Panics
    ///
    /// As `does` does: where the scenario has already said the work does not batch.
    fn writes(&mut self, sql: &str, values: Vec<Value>) {
        self.does(true, Doing::Write(sql.to_owned(), values));
    }

    /// One row's worth of one kind of value.
    ///
    /// # Panics
    ///
    /// As `writes` does: where the scenario has already said the work does not batch.
    fn inserts(&mut self, column: &str, value: Value) {
        self.writes(
            &format!("insert into batched_values (name, {column}) values ('v', $1)"),
            vec![value],
        );
    }

    /// The work is done the first time anything asks what came of it.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made its database.
    async fn done(&mut self) -> &Result<(), Failure> {
        if self.ended.is_none() {
            let unit_of_work = UnitOfWork::new(self.database().pool());
            let doing = self.doing.clone();
            let batching = self.batches == Some(true);
            let goes_on = self.goes_on;
            let counts_prepared = self.counts_prepared;
            let mut read = Vec::new();
            let mut place = None;
            let mut prepared = None;
            let mut left = None;
            let all = async || -> Result<(), Failure> {
                for each in doing {
                    match each {
                        Doing::Write(sql, values) => unit_of_work.write(&sql, &values).await?,
                        Doing::WriteToOneRow(sql, values) => {
                            unit_of_work
                                .write_to_one_row(&sql, &values, Box::new(no_row))
                                .await?;
                        }
                        Doing::WriteAnsweringWithItsPlace(name) => {
                            let mut connection = unit_of_work.connection_after_sending().await?;
                            place = Some(
                                sqlx::query_scalar(
                                    "insert into batched_values (name) values ($1) returning place",
                                )
                                .bind(name)
                                .fetch_one(connection.get())
                                .await?,
                            );
                        }
                        Doing::Read => {
                            let mut connection = unit_of_work.connection_after_sending().await?;
                            read = sqlx::query_scalar(
                                "select name from batched_values order by place",
                            )
                            .fetch_all(connection.get())
                            .await?;
                        }
                        Doing::AskForTheConnection => drop(unit_of_work.connection()?),
                        Doing::Fail => return Err(work_failed()),
                    }
                }
                if counts_prepared {
                    prepared = Some(
                        sqlx::query_scalar(PREPARED)
                            .fetch_one(unit_of_work.connection_after_sending().await?.get())
                            .await?,
                    );
                }
                Ok(())
            };
            let ended = unit_of_work
                .in_transaction(async || {
                    let outcome = if batching && goes_on {
                        let _ = unit_of_work.batching_writes(all).await;
                        Ok(())
                    } else if batching {
                        unit_of_work.batching_writes(all).await
                    } else {
                        all().await
                    };
                    if counts_prepared && outcome.is_ok() {
                        left = Some(
                            sqlx::query_scalar(PREPARED)
                                .fetch_one(unit_of_work.connection()?.get())
                                .await?,
                        );
                    }
                    outcome
                })
                .await;
            self.read = read;
            self.place = place;
            self.prepared = prepared;
            self.left = left;
            self.ended = Some(ended);
        }
        self.ended.as_ref().expect("how the work ended")
    }

    /// Does the work, and holds that it did not fail.
    ///
    /// # Panics
    ///
    /// Where the work failed, or as `done` does: where the scenario has not made its database.
    async fn did_not_fail(&mut self) {
        if let Err(failure) = self.done().await {
            panic!("The work failed: {failure}");
        }
    }

    /// Does the work, and answers how it failed.
    ///
    /// # Panics
    ///
    /// Where the work did not fail, or as `done` does: where the scenario has not made its
    /// database.
    async fn failure(&mut self) -> &Failure {
        self.done()
            .await
            .as_ref()
            .expect_err("The work did not fail.")
    }

    /// The names the work left in the table, in the order they were written.
    ///
    /// # Panics
    ///
    /// Where the work failed, where the scenario has not made its database, or where the database
    /// cannot be read.
    async fn names_kept(&mut self) -> Vec<String> {
        self.did_not_fail().await;
        sqlx::query_scalar("select name from batched_values order by place")
            .fetch_all(&self.database().pool())
            .await
            .expect("the names kept")
    }

    /// How many rows the work left in the table, whether it failed or not.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made its database, or where the database cannot be read.
    async fn count_kept(&mut self) -> i64 {
        let _ = self.done().await;
        sqlx::query_scalar("select count(*) from batched_values")
            .fetch_one(&self.database().pool())
            .await
            .expect("how many are kept")
    }

    /// One value of its own kind, read back as the database holds it.
    ///
    /// # Panics
    ///
    /// Where the work failed, where the scenario has not made its database, or where the database
    /// cannot be read or holds no value of that kind in `column`.
    async fn kept<T>(&mut self, column: &str) -> T
    where
        T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
    {
        self.did_not_fail().await;
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select {column} from batched_values where name = 'v'"
        )))
        .fetch_one(&self.database().pool())
        .await
        .expect("the value kept")
    }
}

// Each row says when the message that wrote it arrived, which is the same moment for every
// statement of one message and another for the next. So how many messages the work's writes were
// sent as is read from what they wrote, with nothing put between the work and its connection.
/// Makes the scenario's database, with the table its work writes to.
///
/// # Panics
///
/// Where the database cannot be reached, or does not make the table.
#[given(expr = "a place to keep values")]
async fn a_place_to_keep_values(world: &mut Batching) {
    let database = ScenarioDatabase::create_empty().await;
    sqlx::raw_sql(
        "create table batched_values (
           place        serial primary key,
           name         text unique,
           text_value   text,
           number_value integer,
           moment       timestamptz,
           list         integer[],
           words        text[],
           parts        jsonb,
           sent_at      timestamptz not null default statement_timestamp()
         )",
    )
    .execute(&database.pool())
    .await
    .expect("a place to keep values");
    world.database = Some(database);
}

/// Holds that there is a database for the work to be done over, which is made when the work is
/// done.
///
/// # Panics
///
/// Where the scenario has not made its database.
#[given(expr = "a unit of work")]
fn a_unit_of_work(world: &mut Batching) {
    // Made when the work is done, over the scenario's database. This step says out loud what the
    // scenario is standing on.
    assert!(world.database.is_some());
}

// Writing --------------------------------------------------------------------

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

// Writing one row's worth of each kind of value -------------------------------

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

// Writing a row that must be changed ------------------------------------------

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

// What came of it ------------------------------------------------------------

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
