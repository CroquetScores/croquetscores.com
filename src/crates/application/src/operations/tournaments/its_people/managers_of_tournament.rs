//! The managers of a tournament, as a manager lists them: to see who else runs it, and to take one
//! off.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{
    ManagedOrWrittenTo, accounts_of, managed_or_written_to_by,
};
use crate::ports::events::event_store::EventStore;

/// The managers of the tournament `tournament`, as the account the reader is signed in to lists
/// them. It names that account and never one the reader chose.
#[derive(Debug)]
pub struct ManagersOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

/// One of a tournament's managers, as a manager lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedManager {
    /// The account's id, which is what taking the manager off names them by.
    pub id: String,
    /// The account's name, which is what a reader knows somebody by.
    pub name: String,
    /// Whether it is the account asking, since taking oneself off is taking away one's own way
    /// back to the tournament.
    pub is_reader: bool,
    /// The account's email address, which is what it is written to by. Answered only to an
    /// administrator and to a world ranking officer, who write to the managers, and to nobody
    /// else.
    pub email_address: Option<String>,
}

/// A tournament's managers, and whether the reader may change them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagersListed {
    /// Every manager, in the order they were made, whoever created it first.
    pub managers: Vec<ListedManager>,
    /// Whether the reader may make somebody a manager and take one off, which a manager and an
    /// administrator may while the tournament is not archived, and a world ranking officer with no
    /// part in the tournament, who only reads them, may not.
    pub may_change: bool,
}

impl Query for ManagersOfTournament {
    type Answer = ManagersListed;
}

/// What listing a tournament's managers is done by.
pub struct ManagersOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ManagersOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ManagersOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ManagersOfTournamentHandler<E> {
    /// Listing the managers of the tournaments kept in `tournaments`, named as the accounts kept
    /// in `accounts` are.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
        }
    }
}

/// Every account that manages the tournament, in the order they were made managers, whoever
/// created it first, as its managers, an administrator and a world ranking officer of its sport
/// list them. A forgotten account is not answered, though the tournament still counts it among
/// its managers until somebody takes it off, and nor is one never confirmed, which has no name to
/// answer it by: only a confirmed account signs in, so only one brought over by the import
/// could be one.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for ManagersOfTournamentHandler<E> {
    type Query = ManagersOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Account::email_address` or `managed_or_written_to_by` does,
    /// and each says why it does not.
    async fn handle(&self, query: &ManagersOfTournament) -> Result<ManagersListed, Failure> {
        let ManagedOrWrittenTo {
            by,
            tournament,
            may_change,
            may_write,
        } = managed_or_written_to_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "ManagersOfTournament.NoSuchTournament",
        )
        .await?;
        let managers = accounts_of(&self.accounts, tournament.managers())
            .await?
            .into_iter()
            .filter_map(|account| {
                Some(ListedManager {
                    id: account.id().value().to_owned(),
                    name: account.name()?.as_str().to_owned(),
                    is_reader: account.id() == by.account(),
                    // Only those who write to the managers are told another's address.
                    email_address: may_write.then(|| account.email_address().to_string()),
                })
            })
            .collect();
        Ok(ManagersListed {
            managers,
            may_change,
        })
    }
}
