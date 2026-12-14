//! Removing the server's log from before the last hour, as an administrator asks for it, when what
//! is there is noise they have finished with, such as the lines written while they were looking for
//! something. Answers how many entries were removed, so that the page can say so and nothing is lost
//! without being told of.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::moments::{AN_HOUR, shifted_by};
use crate::operations::accounts::role_operations::administrator_asking;
use crate::server_log::ServerLog;

/// Pruning the log, as the account `account` asks.
#[derive(Debug)]
pub struct PruneLog {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
}

impl PruneLog {
    /// Pruning, asked for at `requested_at`.
    #[must_use]
    pub fn new(account: impl Into<String>, requested_at: ReadOnlyDate) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
        }
    }
}

impl Command for PruneLog {
    type Answer = u64;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What pruning the log is done by.
pub struct PruneLogHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    log: Arc<dyn ServerLog>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PruneLogHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PruneLogHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PruneLogHandler<E> {
    /// Pruning `log`, for the administrators among `accounts`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        log: Arc<dyn ServerLog>,
    ) -> Self {
        Self { accounts, log }
    }
}

/// Only an administrator can ask, and nothing is removed for anybody else. The hour is counted back
/// from when the administrator asked, so that the last hour is what is still being written, and what
/// a reader who has only just met an error is about to be looked up by.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for PruneLogHandler<E> {
    type Command = PruneLog;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where a moment it moves is moved further from the start of 1970 than a moment can be, as
    /// `shifted_by` says, which no length the application moves by comes near.
    async fn handle(&self, command: &PruneLog) -> Result<u64, Failure> {
        administrator_asking(&self.accounts, &command.account).await?;
        let asked = command.stamp().requested_at();
        self.log.remove_before(shifted_by(asked, -AN_HOUR)).await
    }
}
