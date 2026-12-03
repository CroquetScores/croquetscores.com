// The steps of reading the server's log, over the world of the application's features about
// accounts: reads sent through the mediator the server log is stood up in, as an administrator
// sends them from the logs page. Included by the steps of reading the log.
use croquetscores_application::operations::logs::log_entries::LogEntries;
use croquetscores_application::server_log::LogEntry;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    fn entries_read(&self) -> &[LogEntry] {
        assert_eq!(self.failure, None, "Reading was refused.");
        self.log_read.as_deref().expect("Nothing has been read.")
    }

    async fn read_the_log(
        &mut self,
        reader: &str,
        severity: Option<&str>,
        mentioning: Option<&str>,
    ) {
        let query = LogEntries {
            account: self.the_account_at(reader).await.id().value().to_owned(),
            severity: severity.map(str::to_owned),
            mentioning: mentioning.map(str::to_owned),
        };
        let outcome = self.mediator().query(query).await;
        self.log_read = self.answered_or_refused(outcome);
    }
}

// A severity is written bare, as the log names it, or in quotes where the scenario means one the
// log does not write in. A part the step does not say is an empty capture, and so is told from a
// text of nothing by the quotes round what is said, which are kept in the capture for that.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" reads the log(?: from the severity ("[^"]*"|\w+))?(?: mentioning ("[^"]*"))?$"#
)]
async fn reads_the_log(world: &mut Accounts, reader: String, severity: String, mentioning: String) {
    let said = |written: &str| (!written.is_empty()).then(|| written.trim_matches('"').to_owned());
    world
        .read_the_log(
            &reader,
            said(&severity).as_deref(),
            said(&mentioning).as_deref(),
        )
        .await;
}

#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.entries_read().len(), count);
}

#[then(expr = "the first entry answered says {string}")]
fn first_says(world: &mut Accounts, said: String) {
    assert_eq!(
        world
            .entries_read()
            .first()
            .map(|entry| entry.message.as_str()),
        Some(said.as_str())
    );
}

#[then(expr = "the first entry answered was written at {string}")]
fn first_written_at(world: &mut Accounts, written_at: String) {
    assert_eq!(
        world.entries_read().first().map(|entry| entry.written_at),
        Some(moment(&written_at))
    );
}

#[then(regex = r"^the first entry answered has the severity (\w+)$")]
fn first_has_the_severity(world: &mut Accounts, severity: String) {
    assert_eq!(
        world
            .entries_read()
            .first()
            .map(|entry| entry.severity.name()),
        Some(severity.as_str())
    );
}
