//! The steps of `cli/summarise_log.feature`, carried out against the script's own function over a
//! journal of the scenario's own (`support/logs/stand_in_journal.rs`), read by the same reader as
//! the site's, with a Claude and a mail sender the scenario can
//! read and take down. What Claude was asked is what the script would have sent to the Messages
//! API, so that what it was given is read from the request and not from what the script says it
//! sent. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (AI.md section 1).
use crate::stand_in_journal;

use std::str::FromStr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::server_log::{LogEntry, LogFilter, ServerLog};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::cli::summarise_log::{
    MOST_ENTRIES, SummaryWorld, run_summarise_log,
};
use croquetscores_infrastructure::logs::journal_server_log::JournalServerLog;
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};

use stand_in_journal::{StandInJournal, site_line};

/// What the scenario says of the world the script runs in, and what the script did in it.
#[derive(Debug, Default)]
struct Seen {
    /// What Claude writes, or none where it cannot be reached.
    writes: Option<String>,
    email_fails: bool,
    asked: Vec<Value>,
    emails: Vec<EmailToSend>,
    said: Vec<String>,
}

#[derive(Debug, Default, World)]
struct Summary {
    journal: Option<StandInJournal>,
    now: Option<ReadOnlyDate>,
    administrator: String,
    seen: Arc<Mutex<Seen>>,
    exit: Option<Exit>,
}

/// The features write a moment without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}

/// The world the script is handed: the scenario's journal, read as the script reads the site's,
/// and a Claude and a mail sender that keep what they were given.
struct Handed {
    administrator: String,
    now: ReadOnlyDate,
    log: JournalServerLog,
    seen: Arc<Mutex<Seen>>,
}

impl Handed {
    /// What the script has been seen to do, held until the guard is dropped.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.seen.lock().expect("what was seen")
    }
}

#[async_trait]
impl SummaryWorld for Handed {
    fn administrator(&self) -> String {
        self.administrator.clone()
    }

    fn now(&self) -> ReadOnlyDate {
        self.now
    }

    /// The entries of the log `filter` asks for, newest first.
    async fn read(&self, filter: &LogFilter) -> Result<Vec<LogEntry>, Failure> {
        self.log.read(filter).await
    }

    /// Asks Claude, with `request` as the Messages API takes it, and answers as that API answers.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    async fn ask(&self, request: &Value) -> Result<Value, Failure> {
        let mut seen = self.seen();
        seen.asked.push(request.clone());
        let Some(writes) = seen.writes.clone() else {
            return Err("Claude cannot be reached.".into());
        };
        Ok(json!({ "content": [{ "type": "text", "text": writes }] }))
    }

    /// Sends the email.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        let mut seen = self.seen();
        if seen.email_fails {
            return Err("The mail sender is down.".into());
        }
        seen.emails.push(email.clone());
        Ok(())
    }

    /// Says `line` to whoever ran the script.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    fn say(&self, line: &str) {
        self.seen().said.push(line.to_owned());
    }
}

impl Summary {
    /// The scenario's journal.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made one.
    fn journal(&self) -> &StandInJournal {
        self.journal
            .as_ref()
            .expect("There is no journal of the site's.")
    }

    /// Has the journal hold a line of the site's, written and taken at `written_at`.
    ///
    /// # Panics
    ///
    /// Where the scenario has not made its journal, or it cannot be written.
    fn hold(&self, written_at: ReadOnlyDate, line: &str) {
        let journal = self.journal();
        journal.hold(&[journal.entry(line, written_at, None)]);
    }

    /// What the script has been seen to do, held until the guard is dropped.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.seen.lock().expect("what was seen")
    }

    /// Everything Claude was given, the first time it was asked.
    ///
    /// # Panics
    ///
    /// Where Claude was not asked, where what it was asked has no messages, or where a lock on what
    /// was seen has been poisoned by a panic while it was held.
    fn given_text(&self) -> String {
        let seen = self.seen();
        let request = seen.asked.first().expect("Claude was not asked.");
        request["messages"]
            .as_array()
            .expect("the messages")
            .iter()
            .filter_map(|message| message["content"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The last email the script sent.
    ///
    /// # Panics
    ///
    /// Where no email was sent, or where a lock on what was seen has been poisoned by a panic while
    /// it was held.
    fn last_email(&self) -> EmailToSend {
        self.seen()
            .emails
            .last()
            .cloned()
            .expect("No email was sent.")
    }

    /// The subject and the body of the last email the script sent, a line between them.
    ///
    /// # Panics
    ///
    /// As `last_email` does: where no email was sent, or where a lock on what was seen has been
    /// poisoned by a panic while it was held.
    fn email_text(&self) -> String {
        let email = self.last_email();
        format!("{}\n{}", email.subject, email.body)
    }

    /// How the summary ended.
    ///
    /// # Panics
    ///
    /// Where the summary has not been run.
    fn exit(&self) -> Exit {
        self.exit.expect("The summary has not been run.")
    }
}

// The scene -------------------------------------------------------------------

#[given(expr = "the site's journal")]
fn the_sites_journal(world: &mut Summary) {
    world.journal = Some(StandInJournal::create());
}

/// Has the script run at the moment `written`.
///
/// # Panics
///
/// Where `written` is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Summary, written: String) {
    world.now = Some(moment(&written));
}

#[given(expr = "the administrator is {string}")]
fn the_administrator_is(world: &mut Summary, address: String) {
    world.administrator = address;
}

/// Has Claude write the summary `text` when it is asked.
///
/// # Panics
///
/// Where a lock on what was seen has been poisoned by a panic while it was held.
#[given(expr = "a Claude that writes the summary {string}")]
fn a_claude_that_writes(world: &mut Summary, text: String) {
    world.seen().writes = Some(text);
}

/// Has Claude be out of reach when it is asked.
///
/// # Panics
///
/// Where a lock on what was seen has been poisoned by a panic while it was held.
#[given(expr = "a Claude that cannot be reached")]
fn a_claude_that_cannot_be_reached(world: &mut Summary) {
    world.seen().writes = None;
}

/// Takes the journal away, so that reading it fails as it does where the journal is not there.
///
/// # Panics
///
/// Where the scenario has not made its journal, or it cannot be taken away.
#[given(expr = "the log cannot be read")]
fn the_log_cannot_be_read(world: &mut Summary) {
    world.journal().take_away();
}

/// Has the mail sender refuse to send.
///
/// # Panics
///
/// Where a lock on what was seen has been poisoned by a panic while it was held.
#[given(expr = "email cannot be sent")]
fn email_cannot_be_sent(world: &mut Summary) {
    world.seen().email_fails = true;
}

/// An entry, as the logger wrote it and the journal took it. A part the step does not say is an
/// empty capture.
///
/// # Panics
///
/// Where `written_at` is not a moment, `severity` names no level, or the scenario has not made its
/// journal.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "([^"]*)" at the severity (\w+)(?: with the reference "([^"]*)")?$"#
)]
fn an_entry(
    world: &mut Summary,
    written_at: String,
    message: String,
    severity: String,
    reference: String,
) {
    let reference = Some(reference.as_str()).filter(|written| !written.is_empty());
    let written_at = moment(&written_at);
    world.hold(
        written_at,
        &site_line(Some(written_at), &message, Some(&severity), reference),
    );
}

/// The line the site writes for a request at Info, as `requests/log.rs` writes it: the address
/// asked for, and the address the request came from.
///
/// # Panics
///
/// Where `written_at` is not a moment, or the scenario has not made its journal.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^a request for "([^"]*)" from the address "([^"]*)" logged at "([^"]*)"$"#)]
fn a_request_logged(world: &mut Summary, address: String, from: String, written_at: String) {
    let written_at = moment(&written_at);
    let line = json!({
        "level": 30,
        "time": written_at.to_millis(),
        "msg": "incoming request",
        "reqId": "req-1",
        "req": { "method": "GET", "url": address, "remoteAddress": from },
    });
    world.hold(written_at, &line.to_string());
}

/// A reference that is an email address after so many letters, so that where the entry's other
/// details are cut short can fall within the address.
///
/// # Panics
///
/// Where `written_at` is not a moment, `severity` names no level, or the scenario has not made its
/// journal.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "([^"]*)" at the severity (\w+) with the reference "([^"]*)" after (\d+) letters$"#
)]
fn an_entry_with_a_long_reference(
    world: &mut Summary,
    written_at: String,
    message: String,
    severity: String,
    reference: String,
    letters: usize,
) {
    let reference = format!("{} {reference}", "x".repeat(letters));
    let written_at = moment(&written_at);
    world.hold(
        written_at,
        &site_line(
            Some(written_at),
            &message,
            Some(&severity),
            Some(&reference),
        ),
    );
}

/// Keeps `count` entries written at `written_at` at `severity`, each saying a number of its own.
///
/// # Panics
///
/// Where `written_at` is not a moment, `severity` names no level, or the scenario has not made its
/// journal.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^(\d+) entries written at "([^"]*)" at the severity (\w+)$"#)]
fn entries_written(world: &mut Summary, count: usize, written_at: String, severity: String) {
    let written_at = moment(&written_at);
    let journal = world.journal();
    let entries: Vec<Value> = (0..count)
        .map(|each| {
            journal.entry(
                &site_line(
                    Some(written_at),
                    &format!("Entry {each}"),
                    Some(&severity),
                    None,
                ),
                written_at,
                None,
            )
        })
        .collect();
    journal.hold(&entries);
}

/// Runs the summary script in the world the scenario has said.
///
/// # Panics
///
/// Where the scenario has named no moment, or has made no journal.
#[when(expr = "the summary is run")]
async fn the_summary_is_run(world: &mut Summary) {
    let handed = Handed {
        administrator: world.administrator.clone(),
        now: world.now.expect("No moment has been named."),
        log: JournalServerLog::new(world.journal().program()),
        seen: Arc::clone(&world.seen),
    };
    world.exit = Some(run_summarise_log(&handed).await);
}

// What Claude was given ---------------------------------------------------------

/// Checks Claude was given the entry `message`.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was not given it; or where a lock on
/// what was seen has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "Claude was given the entry {string}")]
fn claude_was_given_the_entry(world: &mut Summary, message: String) {
    assert!(
        world.given_text().contains(&message),
        "Claude was not given it."
    );
}

/// Not asked at all is not given it.
///
/// # Panics
///
/// Where Claude was asked with no messages, or was given it; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "Claude was not given the entry {string}")]
fn claude_was_not_given_the_entry(world: &mut Summary, message: String) {
    if world.seen().asked.is_empty() {
        return;
    }
    assert!(
        !world.given_text().contains(&message),
        "Claude was given it."
    );
}

/// Checks Claude was given the text `text`.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was not given it; or where a lock on
/// what was seen has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "Claude was given the text {string}")]
fn claude_was_given_the_text(world: &mut Summary, text: String) {
    assert!(
        world.given_text().contains(&text),
        "Claude was not given it."
    );
}

/// Checks Claude was not given the text `text`, having been asked.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was given it; or where a lock on what
/// was seen has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "Claude was not given the text {string}")]
fn claude_was_not_given_the_text(world: &mut Summary, text: String) {
    assert!(!world.given_text().contains(&text), "Claude was given it.");
}

/// An entry is given on a line of its own, as an object.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was given another number of entries;
/// or where a lock on what was seen has been poisoned by a panic while it was held.
#[then(expr = "Claude was given {int} entries")]
fn claude_was_given_so_many(world: &mut Summary, count: usize) {
    let given = world
        .given_text()
        .lines()
        .filter(|line| line.starts_with('{'))
        .count();
    assert_eq!(given, count);
}

/// Whether Claude was told there were more entries than it was given.
///
/// # Panics
///
/// As `Summary::given_text` does: where Claude was not asked, where what it was asked has no
/// messages, or where a lock on what was seen has been poisoned by a panic while it was held.
fn told_of_more(world: &Summary) -> bool {
    world
        .given_text()
        .contains(&format!("more than {MOST_ENTRIES} entries"))
}

/// Checks Claude was told there were more entries than it was given.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was not told; or where a lock on what
/// was seen has been poisoned by a panic while it was held.
#[then(expr = "Claude was told there were more entries than it was given")]
fn claude_was_told_of_more(world: &mut Summary) {
    assert!(told_of_more(world), "Claude was not told.");
}

/// Checks Claude was not told there were more entries than it was given, having been asked.
///
/// # Panics
///
/// Where Claude was not asked, was asked with no messages, or was told; or where a lock on what was
/// seen has been poisoned by a panic while it was held.
#[then(expr = "Claude was not told there were more entries than it was given")]
fn claude_was_not_told_of_more(world: &mut Summary) {
    assert!(!told_of_more(world), "Claude was told.");
}

/// Checks Claude was given no tools the first time it was asked.
///
/// # Panics
///
/// Where Claude was not asked, or was given tools; or where a lock on what was seen has been
/// poisoned by a panic while it was held.
#[then(expr = "Claude was given no way to act")]
fn claude_was_given_no_way_to_act(world: &mut Summary) {
    let seen = world.seen();
    let request = seen.asked.first().expect("Claude was not asked.");
    assert!(request.get("tools").is_none(), "Claude was given tools.");
}

/// Checks Claude was not asked.
///
/// # Panics
///
/// Where Claude was asked, or where a lock on what was seen has been poisoned by a panic while it
/// was held.
#[then(expr = "Claude was not asked")]
fn claude_was_not_asked(world: &mut Summary) {
    assert!(world.seen().asked.is_empty(), "Claude was asked.");
}

// The email --------------------------------------------------------------------

/// Checks the last email the script sent went to `address`.
///
/// # Panics
///
/// Where no email was sent, or the last went to another address; or where a lock on what was seen
/// has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email was sent to {string}")]
fn an_email_was_sent_to(world: &mut Summary, address: String) {
    assert_eq!(world.last_email().to, address);
}

/// Checks the last email the script sent says `words`, in its subject or its body.
///
/// # Panics
///
/// Where no email was sent, or the last does not say them; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says {string}")]
fn the_email_says(world: &mut Summary, words: String) {
    let text = world.email_text();
    assert!(text.contains(&words), "The email says {text}");
}

/// Checks the last email the script sent does not say `words`, in its subject or its body.
///
/// # Panics
///
/// Where no email was sent, or the last says them; or where a lock on what was seen has been
/// poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email does not contain {string}")]
fn the_email_does_not_contain(world: &mut Summary, words: String) {
    let text = world.email_text();
    assert!(!text.contains(&words), "The email says {text}");
}

/// Checks the last email the script sent says nothing was written at Warn or more severe.
///
/// # Panics
///
/// As `the_email_says` does: where no email was sent, or the last does not say it.
#[then(expr = "the email says that nothing was written at Warn or more severe")]
fn the_email_says_nothing_was_written(world: &mut Summary) {
    the_email_says(
        world,
        "Nothing was written at Warn or more severe".to_owned(),
    );
}

/// Checks the last email the script sent says the summary could not be written.
///
/// # Panics
///
/// As `the_email_says` does: where no email was sent, or the last does not say it.
#[then(expr = "the email says that the summary could not be written")]
fn the_email_says_no_summary(world: &mut Summary) {
    the_email_says(world, "The summary could not be written".to_owned());
}

/// Checks the last email the script sent says the log could not be read.
///
/// # Panics
///
/// As `the_email_says` does: where no email was sent, or the last does not say it.
#[then(expr = "the email says that the log could not be read")]
fn the_email_says_no_log(world: &mut Summary) {
    the_email_says(world, "The log could not be read".to_owned());
}

// Followed by the markup that ends its line, so that 1 is not found in 10.
/// Checks the last email the script sent counts `count` entries at `severity`.
///
/// # Panics
///
/// As `the_email_says` does: where no email was sent, or the last does not say it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the email says there (?:was|were) (\d+) entr(?:y|ies) at (\w+)$")]
fn the_email_says_so_many_at(world: &mut Summary, count: usize, severity: String) {
    the_email_says(world, format!("{severity}: {count}<"));
}

// The count as a word of its own, so that 1 entry is not found in 11 entries, and the word after
// it as the step says it, so that 1 entries is not taken for 1 entry.
/// Checks the last email's subject counts `count` entries, in the word `noun`.
///
/// # Panics
///
/// Where no email was sent, or its subject does not say it; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the email's subject says (\d+) (entry|entries)$")]
fn the_subject_says_so_many(world: &mut Summary, count: usize, noun: String) {
    let subject = world.last_email().subject;
    assert!(
        subject.contains(&format!(" {count} {noun} at")),
        "The subject is {subject}"
    );
}

/// Checks the last email's subject says `words`.
///
/// # Panics
///
/// Where no email was sent, or its subject does not say them; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email's subject says {string}")]
fn the_subject_says(world: &mut Summary, words: String) {
    let subject = world.last_email().subject;
    assert!(subject.contains(&words), "The subject is {subject}");
}

// How it went --------------------------------------------------------------------

/// Checks the summary script ended in success.
///
/// # Panics
///
/// Where the summary has not been run, or it ended in failure; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[then(expr = "the summary script exits with success")]
fn exits_with_success(world: &mut Summary) {
    assert_eq!(world.exit(), Exit::Success, "{:?}", world.seen().said);
}

/// Checks the summary script ended in failure.
///
/// # Panics
///
/// Where the summary has not been run, or it ended in success; or where a lock on what was seen has
/// been poisoned by a panic while it was held.
#[then(expr = "the summary script exits with failure")]
fn exits_with_failure(world: &mut Summary) {
    assert_eq!(world.exit(), Exit::Failure, "{:?}", world.seen().said);
}

/// Checks the summary script said the administrator could not be told.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was seen has been poisoned by a panic while it
/// was held.
#[then(expr = "the summary script says the administrator could not be told")]
fn says_the_administrator_could_not_be_told(world: &mut Summary) {
    let said = world.seen().said.clone();
    assert!(
        said.iter()
            .any(|line| line == "The administrator could not be told."),
        "{said:?}"
    );
}

/// What the runner carries out of these steps: `cli/summarise_log.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/summarise_log.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Each
                // scenario has a journal of its own, removed with its world.
                let writer = Summary::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
