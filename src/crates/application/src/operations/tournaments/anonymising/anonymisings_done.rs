//! The anonymisings done before, as an administrator reads them, so that the site can say who asked
//! for a name to be taken off, when, and how it was checked (`anonymisings_done.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::anonymisings::anonymising::{AnonymisingId, AnonymisingState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::profile::account_names::AccountNames;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::ports::events::event_store::EventStore;

/// Every anonymising done, as the account `account` reads them.
#[derive(Debug)]
pub struct AnonymisingsDone {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
}

/// An anonymising done, as an administrator reads it. The players and the writing are counted and
/// not named: what they were called is what was taken away, and the comment says who asked.
#[derive(Clone, PartialEq, Eq)]
pub struct AnonymisingDone {
    /// Its id, as it is written.
    pub id: String,
    /// When it was done.
    pub done_at: ReadOnlyDate,
    /// What the administrator's account is called; nothing where it has none, as an account
    /// forgotten since has none.
    pub done_by: Option<String>,
    /// How many players it chose.
    pub players: usize,
    /// How many commentaries and notes it took the name out of.
    pub writing: usize,
    /// The administrator's comment, exactly as it was written.
    pub comment: String,
}

// Written out so that the comment, which names the person who asked, reaches no log.
impl std::fmt::Debug for AnonymisingDone {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnonymisingDone")
            .field("id", &self.id)
            .field("done_at", &self.done_at)
            .field("players", &self.players)
            .field("writing", &self.writing)
            .finish_non_exhaustive()
    }
}

impl Query for AnonymisingsDone {
    type Answer = Vec<AnonymisingDone>;
}

/// Where the anonymisings kept are found. Nothing but this asks which there are, so the
/// infrastructure reads them from the events kept of them rather than keeping a read model.
#[async_trait]
pub trait FindsAnonymisings: Send + Sync + 'static {
    /// The id of every anonymising kept, in no order.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn all(&self) -> Result<Vec<AnonymisingId>, Failure>;
}

/// What reading the anonymisings done is done by.
pub struct AnonymisingsDoneHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    anonymisings: Arc<AggregateRepository<AnonymisingState, E>>,
    found: Arc<dyn FindsAnonymisings>,
    names: Arc<dyn AccountNames>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AnonymisingsDoneHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnonymisingsDoneHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AnonymisingsDoneHandler<E> {
    /// Reading the anonymisings `found` finds, from `anonymisings`, for an administrator of
    /// `accounts`, naming who did each by `names`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        anonymisings: Arc<AggregateRepository<AnonymisingState, E>>,
        found: Arc<dyn FindsAnonymisings>,
        names: Arc<dyn AccountNames>,
    ) -> Self {
        Self {
            accounts,
            anonymisings,
            found,
            names,
        }
    }
}

/// Every anonymising kept, newest first, those done at one moment by their ids, so that the order
/// is the same however often it is asked. Only an administrator can ask, since each comment names
/// the person who asked.
///
/// Every one is read, with no pages: an anonymising is done when somebody writes to ask, a handful
/// of times a year. An administrator's account is named by the read model of names rather than
/// loaded, since an account's events include every time it was signed in to.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for AnonymisingsDoneHandler<E> {
    type Query = AnonymisingsDone;

    async fn handle(&self, query: &AnonymisingsDone) -> Result<Vec<AnonymisingDone>, Failure> {
        administrator_asking(&self.accounts, &query.account).await?;
        let mut kept = Vec::new();
        for id in self.found.all().await? {
            // Found among the events, so it is there; one that is not is passed over rather than
            // failing the whole list.
            if let Some(anonymising) = self.anonymisings.load(&id).await? {
                kept.push(anonymising);
            }
        }
        let accounts: Vec<String> = kept
            .iter()
            .map(|anonymising| anonymising.recorded_by().to_string())
            .collect();
        let names = self.names.of(&accounts).await?;
        let mut done: Vec<AnonymisingDone> = kept
            .iter()
            .map(|anonymising| AnonymisingDone {
                id: anonymising.id().to_string(),
                done_at: anonymising.recorded_at(),
                done_by: names.get(&anonymising.recorded_by().to_string()).cloned(),
                players: anonymising.players().len(),
                writing: anonymising.writing().commentaries.len()
                    + anonymising.writing().notes.len(),
                comment: anonymising.comment().to_owned(),
            })
            .collect();
        done.sort_by(|one, other| {
            other
                .done_at
                .to_millis()
                .cmp(&one.done_at.to_millis())
                .then_with(|| one.id.cmp(&other.id))
        });
        Ok(done)
    }
}
