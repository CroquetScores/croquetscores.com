//! The entries of the server's log a page at a time, the newest first, of those written between two
//! times on Sydney's clock, narrowed to a severity and more severe and to those that mention some
//! text, as an administrator reads them to find out what went wrong, usually for a reader who was
//! shown a reference on an error page.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::time_zones::moments_in_time_zone;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::ports::events::event_store::EventStore;
use crate::ports::logs::server_log::{LogEntry, LogFilter, ServerLog, Severity, Starting};

/// The most a page holds (`log_entries.feature`). A busy week of the log is far more than a phone
/// can show, and a thousand is about what a page packed a line to an entry can be read down before
/// narrowing is the quicker way to what is wanted.
const PAGE: usize = 1000;

/// The clock the range is asked for on, which is the one the page shows an entry's time on.
const CLOCK: &str = "Australia/Sydney";

const A_MINUTE: i64 = 60_000;

/// The entries of the log, as the account `account` reads them.
#[derive(Debug)]
pub struct LogEntries {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// Where the range asked for starts, as "2026-10-09T20:00" on Sydney's clock. Refused where it
    /// is none, or empty, as an address that carries none writes it.
    pub from: Option<String>,
    /// Where the range ends, written as `from` is. The whole of its minute is in the range.
    pub to: Option<String>,
    /// A severity as the log names it. None asks for every entry.
    pub severity: Option<String>,
    /// Text to find. None, or only spaces, asks for none.
    pub mentioning: Option<String>,
    /// The id of the entry the page is to be the entries before, the next page older than one
    /// read. Where it is given, `after` is not looked at.
    pub before: Option<String>,
    /// The id of the entry the page is to be the entries after, the page newer than one read.
    pub after: Option<String>,
}

impl Query for LogEntries {
    type Answer = LogPage;
}

/// A page of the log: its entries, the newest first, and whether there are older entries than the
/// last of them and newer than the first, so that the page can say where to go next.
#[derive(Debug, Clone)]
pub struct LogPage {
    /// The entries, the newest first.
    pub entries: Vec<LogEntry>,
    /// Whether there are entries older than the last.
    pub older: bool,
    /// Whether there are entries newer than the first.
    pub newer: bool,
}

/// What reading the log is done by.
pub struct LogEntriesHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    log: Arc<dyn ServerLog>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for LogEntriesHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LogEntriesHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> LogEntriesHandler<E> {
    /// Reading `log`, for the administrators among `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        log: Arc<dyn ServerLog>,
    ) -> Self {
        Self { accounts, log }
    }
}

fn refused(code: &'static str, message: String) -> Failure {
    Box::new(Refused::new(code, message))
}

// The range asked for, as the moment it starts at and the first moment after it. Where a time could
// be two moments, as the clocks change, the range takes in both: it starts at the earlier and ends
// at the later, since an entry too many is passed over and one too few is never known about.
fn range_of(query: &LogEntries) -> Result<(ReadOnlyDate, ReadOnlyDate), Failure> {
    let given = |written: &Option<String>| written.clone().filter(|written| !written.is_empty());
    let from = given(&query.from).ok_or_else(|| {
        refused(
            "LogEntries.FromMissing",
            "The log is asked for from a time.".to_owned(),
        )
    })?;
    let to = given(&query.to).ok_or_else(|| {
        refused(
            "LogEntries.ToMissing",
            "The log is asked for to a time.".to_owned(),
        )
    })?;
    let (starts, _) = moments_in_time_zone(&from, CLOCK).ok_or_else(|| {
        refused(
            "LogEntries.FromInvalid",
            format!("{from} is not a date and a time."),
        )
    })?;
    let not_an_end = || {
        refused(
            "LogEntries.ToInvalid",
            format!("{to} is not a date and a time."),
        )
    };
    let (_, last_minute) = moments_in_time_zone(&to, CLOCK).ok_or_else(not_an_end)?;
    if last_minute < starts {
        return Err(refused(
            "LogEntries.EndsBeforeItStarts",
            format!("The log cannot be read from {from} to {to}, which is before it."),
        ));
    }
    let ends =
        ReadOnlyDate::from_millis(last_minute.to_millis() + A_MINUTE).map_err(|_| not_an_end())?;
    Ok((starts, ends))
}

/// Only an administrator can ask. A severity that is not one the log writes in is refused rather
/// than taken for none, which would quietly show more than was asked for, and it is refused after
/// the reader is known to be an administrator, as every refusal of one is. So is a range that is
/// not one (`range_of`).
///
/// A log that cannot be read is refused as `LogEntries.Unreadable` and not answered as the site
/// failing: the journal is not there in development, and may refuse the site's account on a server,
/// and neither is a fault of the request. Whatever the log failed with is said in the refusal's
/// message, so that it is not lost.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for LogEntriesHandler<E> {
    type Query = LogEntries;

    async fn handle(&self, query: &LogEntries) -> Result<LogPage, Failure> {
        administrator_asking(&self.accounts, &query.account).await?;
        let severity = match query.severity.as_deref() {
            None => None,
            Some(written) => Some(written.parse::<Severity>().map_err(|_| -> Failure {
                Box::new(Refused::new(
                    "LogEntries.UnknownSeverity",
                    format!("There is no severity called {written}."),
                ))
            })?),
        };
        let (starts, ends) = range_of(query)?;
        let mentioning = query
            .mentioning
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        // An entry named by nothing, as an address that carries none writes it, is none.
        let named = |entry: &Option<String>| entry.clone().filter(|entry| !entry.is_empty());
        let starting = match (named(&query.before), named(&query.after)) {
            (Some(entry), _) => Starting::Before(entry),
            (None, Some(entry)) => Starting::After(entry),
            (None, None) => Starting::AtTheNewest,
        };
        // One more than a page, so that whether there is more beyond it is known without another
        // reading.
        let mut entries = self
            .log
            .read(&LogFilter {
                severity,
                mentioning,
                since: Some(starts),
                until: Some(ends),
                starting: starting.clone(),
                limit: u32::try_from(PAGE + 1).unwrap_or(u32::MAX),
            })
            .await
            .map_err(|failure| -> Failure {
                Box::new(Refused::new(
                    "LogEntries.Unreadable",
                    format!("The log cannot be read: {failure}"),
                ))
            })?;
        let beyond = entries.len() > PAGE;
        Ok(match starting {
            Starting::AtTheNewest => {
                entries.truncate(PAGE);
                LogPage {
                    entries,
                    older: beyond,
                    newer: false,
                }
            }
            // The entry it starts from is newer, so there are always newer entries. Only where the
            // address was written by hand, starting from an entry the narrowing leaves out, may
            // none of them be narrowed to; a page that says so then costs less than reading the
            // other way every time to be sure. The same is so of `older` after an entry.
            Starting::Before(_) => {
                entries.truncate(PAGE);
                LogPage {
                    entries,
                    older: beyond,
                    newer: true,
                }
            }
            // The entries after an entry are the nearest it, newest first, so the one beyond the
            // page is the newest and goes; and the entry it starts from is older.
            Starting::After(_) => {
                if beyond {
                    entries.remove(0);
                }
                LogPage {
                    entries,
                    older: true,
                    newer: beyond,
                }
            }
        })
    }
}
