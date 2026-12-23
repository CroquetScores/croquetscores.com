//! The steps of reading the server's log, over the world of the application's features about
//! accounts: reads sent through the mediator the server log is stood up in, as an administrator
//! sends them from the logs page. Included by the steps of reading the log.
use croquetscores_application::operations::logs::log_entries::{LogEntries, LogPage};
use croquetscores_application::ports::logs::server_log::{LogEntry, Starting};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// The page the last reading of the log answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused.
    fn log_page_read(&self) -> &LogPage {
        assert_eq!(self.failure, None, "Reading was refused.");
        self.log_read.as_ref().expect("Nothing has been read.")
    }

    /// The entries the last reading of the log answered.
    ///
    /// # Panics
    ///
    /// As `log_page_read` does.
    fn entries_read(&self) -> &[LogEntry] {
        &self.log_page_read().entries
    }

    /// Asks the mediator for the entries of the log as the account at `reader`, from `severity`,
    /// mentioning `mentioning`, and before or after an entry where they are given, and keeps what
    /// it answered.
    ///
    /// # Panics
    ///
    /// Where `reader` is not an email address, nothing keeps accounts, no account is found at
    /// `reader` or it cannot be read back, no part of the application has been stood up, or asking
    /// the mediator panics, as `Mediator::query` says.
    async fn read_the_log(
        &mut self,
        reader: &str,
        severity: Option<&str>,
        mentioning: Option<&str>,
        starting: Starting,
    ) {
        let (before, after) = match starting {
            Starting::AtTheNewest => (None, None),
            Starting::Before(entry) => (Some(entry), None),
            Starting::After(entry) => (None, Some(entry)),
        };
        let query = LogEntries {
            account: self.the_account_at(reader).await.id().value().to_owned(),
            from: self.log_from.clone(),
            to: self.log_to.clone(),
            severity: severity.map(str::to_owned),
            mentioning: mentioning.map(str::to_owned),
            before,
            after,
        };
        let outcome = self.mediator().query(query).await;
        self.log_read = self.answered_or_refused(outcome);
        self.log_reader = Some(reader.to_owned());
    }

    /// The id of the entry the scenario kept saying `message`.
    ///
    /// # Panics
    ///
    /// Where the scenario kept no such entry.
    fn kept_entry(&self, message: &str) -> String {
        self.log_kept
            .get(message)
            .cloned()
            .unwrap_or_else(|| panic!("No entry saying \"{message}\" was kept."))
    }
}

/// Sets where the range the log is read in starts, or ends, on Sydney's clock, or that the reader
/// says nothing of it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the log is to be read (from|to) (?:"([^"]*)" in Sydney|no time)$"#)]
fn the_log_is_to_be_read(world: &mut Accounts, end: String, written: String) {
    let written = Some(written).filter(|written| !written.is_empty());
    if end == "from" {
        world.log_from = written;
    } else {
        world.log_to = written;
    }
}

// A severity is written bare, as the log names it, or in quotes where the scenario means one the
// log does not write in. A part the step does not say is an empty capture, and so is told from a
// text of nothing by the quotes round what is said, which are kept in the capture for that.
/// Reads the log as the account at `reader`, from a severity and mentioning a text where the step
/// says them.
///
/// # Panics
///
/// Where `reader` is not an email address, nothing keeps accounts, no account is found at `reader`
/// or it cannot be read back, no part of the application has been stood up, or asking the mediator
/// panics, as `Mediator::query` says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" reads the log(?: from the severity ("[^"]*"|\w+))?(?: mentioning ("[^"]*"))?(?: (before|after) the entry "([^"]*)")?$"#
)]
async fn reads_the_log(
    world: &mut Accounts,
    reader: String,
    severity: String,
    mentioning: String,
    way: String,
    entry: String,
) {
    let said = |written: &str| (!written.is_empty()).then(|| written.trim_matches('"').to_owned());
    let starting = match way.as_str() {
        "before" => Starting::Before(world.kept_entry(&entry)),
        "after" => Starting::After(world.kept_entry(&entry)),
        _ => Starting::AtTheNewest,
    };
    world
        .read_the_log(
            &reader,
            said(&severity).as_deref(),
            said(&mentioning).as_deref(),
            starting,
        )
        .await;
}

/// Reads the next page as whoever read the last: the entries before the last one it answered, or
/// after the first, from a severity where the step says.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, it answered no entries, or reading
/// panics, as `reads_the_log` says.
#[when(
    regex = r"^the reader reads the log(?: from the severity (\w+))? (before the last|after the first) entry answered$"
)]
async fn reads_the_next_page(world: &mut Accounts, severity: String, way: String) {
    let reader = world.log_reader.clone().expect("Nothing has been read.");
    let entries = world.entries_read();
    let starting = if way.starts_with("before") {
        Starting::Before(entries.last().expect("No entry was answered.").id.clone())
    } else {
        Starting::After(entries.first().expect("No entry was answered.").id.clone())
    };
    let severity = Some(severity.as_str()).filter(|written| !written.is_empty());
    world.read_the_log(&reader, severity, None, starting).await;
}

/// Checks whether the last page answered says there are older entries, or newer.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or the page says otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the answer says there are (no )?(older|newer) entries$")]
fn the_answer_says(world: &mut Accounts, none: String, which: String) {
    let page = world.log_page_read();
    let said = if which == "older" {
        page.older
    } else {
        page.newer
    };
    assert_eq!(
        said,
        none.is_empty(),
        "The page says older: {}, newer: {}.",
        page.older,
        page.newer
    );
}

/// Checks how many entries of the log are answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or another number of entries are
/// answered.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.entries_read().len(), count);
}

/// Checks what the first entry answered says.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or the first entry says something
/// else, or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks when the first entry answered was written.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, `written_at` cannot be read as a
/// moment, or the first entry was written at another moment, or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first entry answered was written at {string}")]
fn first_written_at(world: &mut Accounts, written_at: String) {
    assert_eq!(
        world.entries_read().first().map(|entry| entry.written_at),
        Some(moment(&written_at))
    );
}

/// Checks the severity of the first entry answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or the first entry has another
/// severity, or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
