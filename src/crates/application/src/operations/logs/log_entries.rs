//! The newest entries of the server's log, narrowed to a severity and more severe and to those that
//! mention some text, as an administrator reads them to find out what went wrong, usually for a
//! reader who was shown a reference on an error page.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::operations::accounts::role_operations::administrator_asking;
use crate::query::Query;
use crate::query_handler::QueryHandler;
use crate::server_log::{LogEntry, LogFilter, ServerLog, Severity};

/// The most that is answered. A busy week of the log is far more than a phone can show, and
/// narrowing it is what the filters are for.
const MOST_ANSWERED: u32 = 200;

/// The entries of the log, as the account `account` reads them.
#[derive(Debug)]
pub struct LogEntries {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// A severity as the log names it. None asks for every entry.
    pub severity: Option<String>,
    /// Text to find. None, or only spaces, asks for none.
    pub mentioning: Option<String>,
}

impl Query for LogEntries {
    type Answer = Vec<LogEntry>;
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

/// Only an administrator can ask. A severity that is not one the log writes in is refused rather
/// than taken for none, which would quietly show more than was asked for, and it is refused after
/// the reader is known to be an administrator, as every refusal of one is.
///
/// A log that cannot be read is refused as `LogEntries.Unreadable` and not answered as the site
/// failing: the journal is not there in development, and may refuse the site's account on a server,
/// and neither is a fault of the request. Whatever the log failed with is said in the refusal's
/// message, so that it is not lost.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for LogEntriesHandler<E> {
    type Query = LogEntries;

    async fn handle(&self, query: &LogEntries) -> Result<Vec<LogEntry>, Failure> {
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
        let mentioning = query
            .mentioning
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        self.log
            .read(&LogFilter {
                severity,
                mentioning,
                since: None,
                limit: MOST_ANSWERED,
            })
            .await
            .map_err(|failure| -> Failure {
                Box::new(Refused::new(
                    "LogEntries.Unreadable",
                    format!("The log cannot be read: {failure}"),
                ))
            })
    }
}
