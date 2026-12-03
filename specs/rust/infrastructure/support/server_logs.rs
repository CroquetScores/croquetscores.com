// The world of the server log's own feature, and its steps: the log kept in Postgres on a database
// of the scenario's own, with entries put in it as the logger's stream writes them and read back
// through the adapter, in a transaction of its own as every reading is. What the application does
// with what is read is for the features of the operations to say. Included by the steps of the
// feature.
use std::sync::Arc;

use croquetscores_application::server_log::{LogEntry, LogFilter, ServerLog, Severity};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::postgres_server_log::PostgresServerLog;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};

use crate::database::ScenarioDatabase;
use crate::server_log_rows::{keep_line, messages_kept};

#[derive(Debug, Default, World)]
pub struct ServerLogs {
    // The database the log is kept in, dropped once the scenario is over.
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    log: Option<Arc<PostgresServerLog>>,
    // What the last reading answered.
    read: Option<Vec<LogEntry>>,
    // How many entries the last removal answered it removed.
    removed: Option<u64>,
}

// The features write a moment as the old site's tests do, without the milliseconds.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

impl ServerLogs {
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("There is no database.")
    }

    // Reads as a request would, in a transaction of its own.
    async fn read_with(&mut self, filter: LogFilter) {
        let log = Arc::clone(self.log.as_ref().expect("There is no log."));
        let read = self
            .unit_of_work
            .as_ref()
            .expect("There is no log.")
            .in_read_only_transaction(|| async move { log.read(&filter).await })
            .await
            .expect("the entries");
        self.read = Some(read);
    }

    fn entries(&self) -> &[LogEntry] {
        self.read.as_deref().expect("Nothing has been read.")
    }
}

fn severity(written: &str) -> Severity {
    Severity::named(written).unwrap_or_else(|| panic!("There is no severity called {written}."))
}

#[given(expr = "a server log kept in the database")]
async fn a_server_log(world: &mut ServerLogs) {
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.log = Some(Arc::new(PostgresServerLog::new(Arc::clone(&unit_of_work))));
    world.unit_of_work = Some(unit_of_work);
    world.database = Some(database);
}

// An entry, as the logger's stream wrote it: when, what it said, how severe it was where the
// scenario says, and the reference a reader was shown where it carried one. A part the step does
// not say is an empty capture.
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "([^"]*)"(?: at the severity (\w+))?(?: with the reference "([^"]*)")?$"#
)]
async fn an_entry(
    world: &mut ServerLogs,
    written_at: String,
    message: String,
    severity: String,
    reference: String,
) {
    let severity = Some(severity.as_str()).filter(|written| !written.is_empty());
    let reference = Some(reference.as_str()).filter(|written| !written.is_empty());
    keep_line(
        world.database(),
        moment(&written_at),
        &message,
        severity,
        reference,
    )
    .await;
}

#[given(regex = r#"^(\d+) entries written at "([^"]*)"$"#)]
async fn entries_written(world: &mut ServerLogs, count: usize, written_at: String) {
    for each in 0..count {
        keep_line(
            world.database(),
            moment(&written_at),
            &format!("Entry {each}"),
            None,
            None,
        )
        .await;
    }
}

// What none of the steps below says is not asked for: no severity, no text, and as many as the
// feature's own reading asks, which is more than any scenario keeps unless it says "at most".
const MANY: u32 = 1000;

#[when(regex = r"^the entries are read(?: from the severity (\w+))?$")]
async fn read(world: &mut ServerLogs, from: String) {
    world
        .read_with(LogFilter {
            severity: (!from.is_empty()).then(|| severity(&from)),
            mentioning: None,
            limit: MANY,
        })
        .await;
}

#[when(regex = r"^at most (\d+) entries are read$")]
async fn read_at_most(world: &mut ServerLogs, limit: u32) {
    world
        .read_with(LogFilter {
            severity: None,
            mentioning: None,
            limit,
        })
        .await;
}

#[when(regex = r#"^the entries are looked up for "([^"]*)"(?: from the severity (\w+))?$"#)]
async fn looked_up(world: &mut ServerLogs, text: String, from: String) {
    world
        .read_with(LogFilter {
            severity: (!from.is_empty()).then(|| severity(&from)),
            mentioning: Some(text),
            limit: MANY,
        })
        .await;
}

#[then(expr = "the first entry read says {string}")]
fn first_says(world: &mut ServerLogs, said: String) {
    assert_eq!(
        world.entries().first().map(|entry| entry.message.as_str()),
        Some(said.as_str())
    );
}

#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) read$")]
fn so_many_read(world: &mut ServerLogs, count: usize) {
    assert_eq!(world.entries().len(), count);
}

#[then(regex = r"^the first entry read has the severity (\w+)$")]
fn first_has_the_severity(world: &mut ServerLogs, written: String) {
    assert_eq!(
        world.entries().first().map(|entry| entry.severity),
        Some(severity(&written))
    );
}

#[then(expr = "no entry is read")]
fn none_read(world: &mut ServerLogs) {
    assert!(world.entries().is_empty(), "Entries were read.");
}

// Removed as a request would, in a transaction of its own.
#[when(regex = r#"^the entries older than "([^"]*)" are removed$"#)]
async fn remove_older(world: &mut ServerLogs, moment_written: String) {
    let log = Arc::clone(world.log.as_ref().expect("There is no log."));
    let at = moment(&moment_written);
    let removed = world
        .unit_of_work
        .as_ref()
        .expect("There is no log.")
        .in_transaction(|| async move { log.remove_before(at).await })
        .await
        .expect("the removal");
    world.removed = Some(removed);
}

#[then(expr = "an entry says {string}")]
async fn an_entry_says(world: &mut ServerLogs, said: String) {
    assert!(
        messages_kept(world.database()).await.contains(&said),
        "No entry says it."
    );
}

#[then(expr = "no entry says {string}")]
async fn no_entry_says(world: &mut ServerLogs, said: String) {
    assert!(
        !messages_kept(world.database()).await.contains(&said),
        "An entry says it."
    );
}

#[then(regex = r"^(\d+) entr(?:y|ies) (?:was|were) removed$")]
fn so_many_removed(world: &mut ServerLogs, count: u64) {
    assert_eq!(world.removed, Some(count));
}
