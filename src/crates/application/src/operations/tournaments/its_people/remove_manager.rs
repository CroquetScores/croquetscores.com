//! Taking somebody off a tournament's managers, named by their account's id, since they are chosen
//! from those the tournament has rather than typed.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{
    account_named, asked_by, refuse_unless_it_may_be_changed, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// Taking somebody off a tournament's managers.
#[derive(Debug)]
pub struct RemoveManager {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The manager to be taken off, as their account's id is written.
    pub manager: String,
}

impl RemoveManager {
    /// A taking off of a manager, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        manager: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            manager: manager.into(),
        }
    }
}

impl Command for RemoveManager {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What taking somebody off a tournament's managers is done by.
pub struct RemoveManagerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RemoveManagerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveManagerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RemoveManagerHandler<E> {
    /// Taking managers off the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask.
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

/// Taking a manager off the tournament, themselves among them, as one of its managers asks. A
/// tournament always has a manager, so taking off the last is the tournament's to refuse, and
/// taking off an account that does not manage it records nothing.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RemoveManagerHandler<E> {
    type Command = RemoveManager;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::remove_manager` does, and it says why it does not.
    async fn handle(&self, command: &RemoveManager) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "RemoveManager.NoSuchTournament",
        )
        .await?;
        // Before the account named is read, so that somebody who may not ask is told only that; the
        // tournament asks the same again, and its refusal is passed on all the same.
        refuse_unless_it_may_be_changed(&tournament, &by)?;
        let manager = account_named(&command.manager)?;
        tournament
            .remove_manager(&manager, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await
    }
}
