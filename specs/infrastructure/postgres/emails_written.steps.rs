//! The steps of `postgres/emails_written.feature`, carried out against the record of emails written
//! kept in Postgres. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (AI.md section 1).
use crate::database;
use crate::lookup;

use lookup::Lookup;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use croquetscores_application::ports::email::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use cucumber::{World, given, then, when};
use tokio::sync::Notify;

/// The features write a moment without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment written as the features write one.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}

#[derive(Debug, Default, World)]
struct Written {
    database: Option<database::ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    moment: Option<ReadOnlyDate>,
    account: Option<AccountId>,
    counted: Option<u64>,
    latest: Lookup<ReadOnlyDate>,
}

impl Written {
    /// The unit of work the record is kept through.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is a record of emails written.
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(self.unit_of_work.as_ref().expect("There is no record."))
    }

    /// The record of emails written, kept in the scenario's database.
    ///
    /// # Panics
    ///
    /// As `unit_of_work` does: where the scenario has not yet said there is a record of emails
    /// written.
    fn record(&self) -> PostgresEmailsWritten {
        PostgresEmailsWritten::new(self.unit_of_work())
    }

    /// The account the scenario writes to.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said which account there is.
    fn the_account(&self) -> WrittenTo {
        WrittenTo::Account(self.account.clone().expect("There is no account."))
    }

    /// Records that an email of `kind` was written to `whom` at `at`.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet said there is a record of emails written, or the database
    /// does not take what is recorded.
    async fn write_to(&self, whom: &WrittenTo, kind: &str, at: ReadOnlyDate) {
        let record = self.record();
        self.unit_of_work()
            .in_transaction(|| async { record.record(whom, kind, at).await })
            .await
            .expect("recorded");
    }

    /// Counts the emails of `kind` written to the scenario's account since `since`, or in all, and
    /// keeps the count.
    ///
    /// # Panics
    ///
    /// Where there is no record or no account yet, or where the database does not answer.
    async fn count_of_kind(&mut self, kind: &str, since: Option<ReadOnlyDate>) {
        let record = self.record();
        let whom = self.the_account();
        let counted = self
            .unit_of_work()
            .in_transaction(|| async { record.count_of_kind(&whom, kind, since).await })
            .await
            .expect("counted");
        self.counted = Some(counted);
    }
}

/// Makes the scenario's database, and the record of emails written kept in it, and an account to
/// write to.
///
/// # Panics
///
/// As `ScenarioDatabase::create` does: where the database server cannot be found or reached, or
/// does not take what is asked of it, or a migration cannot be read or fails.
#[given(expr = "the record of emails written")]
async fn the_record(world: &mut Written) {
    let database = database::ScenarioDatabase::create().await;
    world.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
    world.database = Some(database);
    world.account = Some(AccountId::mint());
}

/// Sets the scenario's moment to `written`.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Written, written: String) {
    world.moment = Some(moment(&written));
}

/// Records an email written to the scenario's account at `at`.
///
/// # Panics
///
/// Where `at` is not a moment as the features write one, where there is no record or no account
/// yet, or where the database does not take what is recorded.
#[given(expr = "an email was written to the account at {string}")]
async fn written_to_the_account(world: &mut Written, at: String) {
    world
        .write_to(&world.the_account(), "Email.AlreadyRegistered", moment(&at))
        .await;
}

/// Records an email of `kind` written to the scenario's account at `at`.
///
/// # Panics
///
/// Where `at` is not a moment as the features write one, where there is no record or no account
/// yet, or where the database does not take what is recorded.
#[given(expr = "an email of the kind {string} was written to the account at {string}")]
async fn of_a_kind_written_to_the_account(world: &mut Written, kind: String, at: String) {
    world
        .write_to(&world.the_account(), &kind, moment(&at))
        .await;
}

/// Records an email written to an account of its own at `at`.
///
/// # Panics
///
/// Where `at` is not a moment as the features write one, where the scenario has not yet said there
/// is a record of emails written, or where the database does not take what is recorded.
#[given(expr = "an email was written to another account at {string}")]
async fn written_to_another(world: &mut Written, at: String) {
    world
        .write_to(
            &WrittenTo::Account(AccountId::mint()),
            "Email.AlreadyRegistered",
            moment(&at),
        )
        .await;
}

/// Counts the emails written to the scenario's account since `since`.
///
/// # Panics
///
/// Where `since` is not a moment as the features write one, where there is no record or no account
/// yet, or where the database does not answer.
#[when(expr = "what was written to the account since {string} is counted")]
async fn counted_since(world: &mut Written, since: String) {
    let record = world.record();
    let whom = world.the_account();
    let counted = world
        .unit_of_work()
        .in_transaction(|| async { record.count_since(&whom, moment(&since)).await })
        .await
        .expect("counted");
    world.counted = Some(counted);
}

/// Counts the emails of `kind` written to the scenario's account since `since`.
///
/// # Panics
///
/// Where `since` is not a moment as the features write one, where there is no record or no account
/// yet, or where the database does not answer.
#[when(expr = "the emails of the kind {string} written to the account since {string} are counted")]
async fn of_a_kind_counted_since(world: &mut Written, kind: String, since: String) {
    world.count_of_kind(&kind, Some(moment(&since))).await;
}

/// Counts every email of `kind` ever written to the scenario's account.
///
/// # Panics
///
/// Where there is no record or no account yet, or where the database does not answer.
#[when(expr = "all the emails of the kind {string} written to the account are counted")]
async fn all_of_a_kind_counted(world: &mut Written, kind: String) {
    world.count_of_kind(&kind, None).await;
}

/// Checks `count` emails were counted.
///
/// # Panics
///
/// Where another number was counted, or nothing was.
#[then(expr = "{int} email(s) is/are counted")]
fn counted(world: &mut Written, count: u64) {
    assert_eq!(world.counted, Some(count));
}

/// Asks when the latest email was written to the scenario's account.
///
/// # Panics
///
/// Where there is no record or no account yet, or where the database does not answer.
#[when(expr = "when the latest email was written to the account is asked")]
async fn latest_asked(world: &mut Written) {
    let record = world.record();
    let whom = world.the_account();
    let latest = world
        .unit_of_work()
        .in_transaction(|| async { record.latest_at(&whom).await })
        .await
        .expect("asked");
    world.latest = latest.into();
}

/// Checks the latest email was written at `at`.
///
/// # Panics
///
/// Where `at` is not a moment as the features write one, where nothing was asked, or where the
/// latest was written at another moment or never.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it was written at {string}")]
fn written_at(world: &mut Written, at: String) {
    assert_eq!(world.latest, Lookup::Found(moment(&at)));
}

// The first counts, says so, takes a moment and then writes; the second counts once the first has
// counted, while the first is still underway, and so has to wait for it to be kept to count what it
// wrote.
/// Has two requests count the emails written to the scenario's account in the hour before its
/// moment, at once, each then recording another.
///
/// # Panics
///
/// Where there is no record, no account or no moment yet, where an hour before the moment is
/// earlier than a moment can be, or where either request fails.
#[when(expr = "two requests count for the account at once, each writing to it afterwards")]
async fn two_count_at_once(world: &mut Written) {
    let unit_of_work = world.unit_of_work();
    let record = world.record();
    let whom = world.the_account();
    let at = world.moment.expect("No moment has been named.");
    let since = ReadOnlyDate::from_millis(at.to_millis() - 60 * 60 * 1000).expect("a moment");
    let first_counted = Notify::new();
    let first = unit_of_work.in_transaction(|| async {
        let counted = record.count_since(&whom, since).await?;
        first_counted.notify_one();
        tokio::time::sleep(Duration::from_millis(200)).await;
        record.record(&whom, "Email.AlreadyRegistered", at).await?;
        Ok(counted)
    });
    let second = async {
        first_counted.notified().await;
        unit_of_work
            .in_transaction(|| async {
                let counted = record.count_since(&whom, since).await?;
                record.record(&whom, "Email.AlreadyRegistered", at).await?;
                Ok(counted)
            })
            .await
    };
    let (first, second) = tokio::join!(first, second);
    first.expect("the first counted");
    world.counted = Some(second.expect("the second counted"));
}

/// Checks the second request counted `count` emails.
///
/// # Panics
///
/// Where it counted another number, or nothing was counted.
#[then(expr = "the second counted {int} email(s)")]
fn the_second_counted(world: &mut Written, count: u64) {
    assert_eq!(world.counted, Some(count));
}

/// What the runner carries out of these steps: `postgres/emails_written.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/postgres/emails_written.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database. A database is dropped once its scenario is
                // over, whether it passed or not.
                let writer = Written::cucumber()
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
