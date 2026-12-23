//! Correcting one of a tournament's tests: everything it is, said again together. Once it has games
//! in use, what they were played as is fixed.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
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
use crate::ports::tournaments::games::Games;

/// `UpdateTest`'s own codes for a team not chosen.
const MISSING: TeamsMissing = TeamsMissing {
    first: "UpdateTest.FirstTeamMissing",
    second: "UpdateTest.SecondTeamMissing",
};

/// Correcting one of a tournament's tests.
#[derive(Debug)]
pub struct UpdateTest {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The test, as its id, which is a competition's, is written.
    pub competition: String,
    /// What the test is now, as it was chosen and typed.
    pub test: TestRequest,
}

impl UpdateTest {
    /// A correction of the test `competition` to `test`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        test: TestRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            test,
        }
    }
}

impl Command for UpdateTest {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a test is updated to must carry, asked as a test to be added is.
#[derive(Debug, Default)]
pub struct UpdateTestValidator;

impl CommandValidator for UpdateTestValidator {
    type Command = UpdateTest;

    fn validate(&self, command: &UpdateTest) -> Vec<BrokenRule> {
        broken_by_test(&command.test, MISSING)
    }
}

/// What correcting a test is done by.
pub struct UpdateTestHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateTestHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateTestHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateTestHandler<E> {
    /// Correcting tests of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, with what has been played in a test asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            games,
        }
    }
}

/// The test corrected as the tournament allows it. What has been played in it is the games' to
/// say, since the tournament does not keep its competitions' games: how many of its matches have
/// started, the most games any two players have played, and whether it has any game kept. Whether
/// the account may correct it, whether the tournament has it and it is a test in use, what the
/// tournament asks of a test's teams and days, and what it may be changed to given what has been
/// played, are the tournament's to refuse.
///
/// Whether it has any game kept is read only where the update says its rules, the one change it
/// matters to. Here the games say it with what else has been played, from the one reading of the
/// test's games, so nothing is saved by not asking.
///
/// Nothing ties what the games said to what is saved, as with a knockout: a game recorded while
/// this request is underway is appended to the test, not the tournament, so neither is refused.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateTestHandler<E> {
    type Command = UpdateTest;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::update_test` does, and it says why it does not.
    async fn handle(&self, command: &UpdateTest) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdateTest.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let values = test_values(&command.test, MISSING)?;
        let played = self.games.played_in(tournament.id(), &id).await?;
        tournament
            .update_test(
                &id,
                &values.details(command.test.rules.as_ref()),
                &played,
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
