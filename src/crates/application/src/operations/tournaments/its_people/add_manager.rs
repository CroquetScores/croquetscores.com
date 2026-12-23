//! Making somebody a manager of a tournament, named by their email address, since that is what the
//! manager asking knows of them.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::profile::accounts_by_address::FindsConfirmedAccountByAddress;
use crate::operations::tournaments::itself::tournament_operations::{
    account_that_can_be_given, asked_by, broken_by_email_address, refuse_unless_it_may_be_changed,
    tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// Making somebody a manager of a tournament.
#[derive(Debug)]
pub struct AddManager {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The email address of whoever is to be made one, as it was typed.
    pub email_address: String,
}

impl AddManager {
    /// A making of a manager, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        email_address: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            email_address: email_address.into(),
        }
    }
}

impl Command for AddManager {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What making somebody a manager must carry, asked on the way in: an email address, taken as one
/// is wherever one is typed.
#[derive(Debug, Default)]
pub struct AddManagerValidator;

impl CommandValidator for AddManagerValidator {
    type Command = AddManager;

    fn validate(&self, command: &AddManager) -> Vec<BrokenRule> {
        broken_by_email_address(&command.email_address)
    }
}

/// What making somebody a manager is done by.
pub struct AddManagerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    by_address: Arc<dyn FindsConfirmedAccountByAddress>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddManagerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddManagerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddManagerHandler<E> {
    /// Making managers of the tournaments kept in `tournaments`, as the accounts kept in `accounts`
    /// ask, of the accounts `by_address` finds.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        by_address: Arc<dyn FindsConfirmedAccountByAddress>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            by_address,
        }
    }
}

/// Making the account at the address typed a manager of the tournament, as one of its managers
/// asks. Nothing is emailed: being made a manager changes what the account can do, and nothing
/// about how it is reached.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddManagerHandler<E> {
    type Command = AddManager;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_manager` does, and it says why it does not.
    async fn handle(&self, command: &AddManager) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddManager.NoSuchTournament",
        )
        .await?;
        refuse_unless_it_may_be_changed(&tournament, &by)?;
        let found = account_that_can_be_given(
            self.by_address.as_ref(),
            &self.accounts,
            &command.email_address,
            "AddManager.NoSuchAccount",
        )
        .await?;
        tournament
            .add_manager(&found, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await
    }
}
