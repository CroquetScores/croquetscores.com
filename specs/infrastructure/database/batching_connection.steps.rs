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

// The steps, a module for each part.
#[path = "support/batching_connection/kinds_of_value.rs"]
mod kinds_of_value;
#[path = "support/batching_connection/what_came_of_it.rs"]
mod what_came_of_it;
#[path = "support/batching_connection/writing.rs"]
mod writing;

pub use what_came_of_it::carried_out;

use crate::database;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::batching_connection::Value;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use cucumber::{World, given};
use database::ScenarioDatabase;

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
