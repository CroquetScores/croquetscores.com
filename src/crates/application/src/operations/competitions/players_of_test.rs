//! The players of a test, as its tournament's managers and scorers list them to choose who won a
//! game in it and who lost.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, TournamentError, TournamentState,
};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, refuse_unless_managed_or_scored_by, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// The players of the test `test` of the tournament `tournament`, as the account the reader is
/// signed in to lists them: its two teams, the first first, each with its players in use. It names
/// that account and never one the reader chose.
#[derive(Debug)]
pub struct PlayersOfTest {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The test, as its id is written, which is a competition's.
    pub test: String,
}

/// One of a test's two teams, with its players in use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamInTest {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What its tests are called by.
    pub short_name: String,
    /// Its players in use, in the team's order.
    pub players: Vec<PlayerInTest>,
}

/// One of the players of a team in a test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerInTest {
    /// Their id, which is what a game names them by.
    pub id: String,
    /// What they are called.
    pub name: String,
}

impl Query for PlayersOfTest {
    type Answer = Vec<TeamInTest>;
}

/// What listing a test's players is done by.
pub struct PlayersOfTestHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PlayersOfTestHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersOfTestHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PlayersOfTestHandler<E> {
    /// Listing the players of the tests of the tournaments kept in `tournaments`, as the accounts
    /// kept in `accounts` ask.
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

/// The test's two teams, the first first, each with its players in use. A test has no players
/// entered in it: its players are its teams', so they are read from the tournament and a player
/// added after the test was is answered. They are listed to enter the test's scores, which an
/// archived tournament and an archived test take none of, so either is refused as entering a score
/// in it is.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for PlayersOfTestHandler<E> {
    type Query = PlayersOfTest;

    async fn handle(&self, query: &PlayersOfTest) -> Result<Vec<TeamInTest>, Failure> {
        let by = asked_by(&self.accounts, &query.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &query.tournament,
            "PlayersOfTest.NoSuchTournament",
        )
        .await?;
        // A scorer enters a test's scores as a manager does.
        refuse_unless_managed_or_scored_by(&tournament, &by)?;
        if tournament.archived() {
            return Err(as_refusal(TournamentError::Archived).into());
        }
        let id = CompetitionId::from_str(&query.test).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The test asked about is not a competition's id.",
            )
        })?;
        let competitions = tournament.competitions();
        let found = competitions
            .iter()
            .find(|each| each.reference.id() == &id)
            .ok_or_else(|| as_refusal(TournamentError::NoSuchCompetition))?;
        if found.reference.archived() {
            return Err(as_refusal(TournamentError::CompetitionArchived).into());
        }
        let CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } = &found.shape
        else {
            return Err(as_refusal(TournamentError::NotATest).into());
        };
        let teams = tournament.teams();
        Ok([first_team, second_team]
            .into_iter()
            .filter_map(|team_id| teams.iter().find(|team| team.id() == team_id))
            .map(|team| TeamInTest {
                id: team.id().to_string(),
                name: team.name().to_string(),
                short_name: team.short_name().to_string(),
                // An archived player plays no game, so they are not answered.
                players: team
                    .players()
                    .into_iter()
                    .filter(|player| !player.archived())
                    .map(|player| PlayerInTest {
                        id: player.id().to_string(),
                        name: player.name().to_string(),
                    })
                    .collect(),
            })
            .collect())
    }
}
