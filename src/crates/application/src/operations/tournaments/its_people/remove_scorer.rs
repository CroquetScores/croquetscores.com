//! Taking somebody off a tournament's scorers, named by their account's id, since they are chosen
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

/// Taking somebody off a tournament's scorers.
#[derive(Debug)]
pub struct RemoveScorer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The scorer to be taken off, as their account's id is written.
    pub scorer: String,
}

impl RemoveScorer {
    /// A taking off of a scorer, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        scorer: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            scorer: scorer.into(),
        }
    }
}

impl Command for RemoveScorer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What taking somebody off a tournament's scorers is done by.
pub struct RemoveScorerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RemoveScorerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveScorerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RemoveScorerHandler<E> {
    /// Taking scorers off the tournaments kept in `tournaments`, as the accounts kept in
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

/// Taking a scorer off the tournament, as one of its managers asks. Taking off an account that
/// does not score it records nothing.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RemoveScorerHandler<E> {
    type Command = RemoveScorer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::remove_scorer` does, and it says why it does not.
    async fn handle(&self, command: &RemoveScorer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "RemoveScorer.NoSuchTournament",
        )
        .await?;
        // Before the account named is read, so that somebody who may not ask is told only that; the
        // tournament asks the same again, and its refusal is passed on all the same.
        refuse_unless_it_may_be_changed(&tournament, &by)?;
        let scorer = account_named(&command.scorer)?;
        tournament
            .remove_scorer(&scorer, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await
    }
}
