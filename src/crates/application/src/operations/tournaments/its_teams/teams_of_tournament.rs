//! The teams of a tournament, as a manager lists them: to find one, correct it, put the teams in
//! order, archive them and restore them, and to choose the two a test is between.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::managed_or_ranked_by;
use crate::ports::events::event_store::EventStore;

/// The teams of the tournament `tournament`, archived ones among them, in the tournament's order,
/// as the account the reader is signed in to lists them. It names that account and never one the
/// reader chose.
#[derive(Debug)]
pub struct TeamsOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

/// One of a tournament's teams, as a manager lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTeam {
    /// Its id, which is what every request about it names it by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What its tests are called by.
    pub short_name: String,
    /// The name of the flag it flies, if any.
    pub flag: Option<String>,
    /// Where its page is found under the tournament.
    pub slug: String,
    /// Whether it is archived.
    pub archived: bool,
    /// Whether it plays in a test in use, since a team that does cannot be archived.
    pub in_a_test: bool,
}

impl Query for TeamsOfTournament {
    type Answer = Vec<ListedTeam>;
}

/// What listing a tournament's teams is done by.
pub struct TeamsOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TeamsOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TeamsOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TeamsOfTournamentHandler<E> {
    /// Listing the teams of the tournaments kept in `tournaments`, as the accounts kept in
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

/// Every team the tournament has, in its order, the archived after those in use. A Standard
/// tournament has none, and is answered with none rather than refused, since asking what it has is
/// not a mistake, and an archived one is answered as it was, since reading it is not changing it.
/// Only its managers, an administrator and a world ranking officer of its sport may ask: an officer
/// changes its team players' world ranking names, and finds them by their teams.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TeamsOfTournamentHandler<E> {
    type Query = TeamsOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `managed_or_ranked_by` does, and it says why it does not.
    async fn handle(&self, query: &TeamsOfTournament) -> Result<Vec<ListedTeam>, Failure> {
        let tournament = managed_or_ranked_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "TeamsOfTournament.NoSuchTournament",
        )
        .await?;
        Ok(tournament
            .teams()
            .into_iter()
            .map(|team| ListedTeam {
                id: team.id().to_string(),
                name: team.name().to_string(),
                short_name: team.short_name().to_string(),
                flag: team.flag().map(ToString::to_string),
                slug: team.slug().to_string(),
                archived: team.archived(),
                // Asked as archiving asks it, so that a list never offers what would be refused.
                in_a_test: tournament.team_in_a_test(team.id()),
            })
            .collect())
    }
}
