//! Adding a test to a tournament played by teams: the two teams it is between, the days it is
//! played on, how many matches it is expected to have, what each is the best of, and the group it
//! is in. It is answered with the new test's id, which is a competition's.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::test_operations::{
    TeamsMissing, TestRequest, broken_by_test, test_values,
};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// `AddTest`'s own codes for a team not chosen.
const MISSING: TeamsMissing = TeamsMissing {
    first: "AddTest.FirstTeamMissing",
    second: "AddTest.SecondTeamMissing",
};

/// Adding a test to a tournament played by teams.
#[derive(Debug)]
pub struct AddTest {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the test is, as it was chosen and typed.
    pub test: TestRequest,
}

impl AddTest {
    /// An adding of `test`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        test: TestRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            test,
        }
    }
}

impl Command for AddTest {
    type Answer = CompetitionId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a test to be added must carry, asked on the way in: two teams chosen, days that can be
/// read, expected matches and a best-of that are whole numbers from 1 up, and a group no longer
/// than a group may be. What the tournament asks of them together is the tournament's.
#[derive(Debug, Default)]
pub struct AddTestValidator;

impl CommandValidator for AddTestValidator {
    type Command = AddTest;

    fn validate(&self, command: &AddTest) -> Vec<BrokenRule> {
        broken_by_test(&command.test, MISSING)
    }
}

/// What adding a test is done by.
pub struct AddTestHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddTestHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddTestHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddTestHandler<E> {
    /// Adding tests to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
    /// ask.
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

/// The test added to the tournament under a new id, which is the answer. Its name and its slug
/// are the tournament's to give, and whether the account may add it, and what the tournament asks
/// of its tests, are the tournament's to refuse. A competition's stream begins with the first
/// thing done to it, so a test has no games, and no stream, until one is added.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddTestHandler<E> {
    type Command = AddTest;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_test` does, and it says why it does not.
    async fn handle(&self, command: &AddTest) -> Result<CompetitionId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddTest.NoSuchTournament",
        )
        .await?;
        let values = test_values(&command.test, MISSING)?;
        let id = CompetitionId::mint();
        tournament
            .add_test(
                &id,
                &values.details(command.test.rules.as_ref()),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
