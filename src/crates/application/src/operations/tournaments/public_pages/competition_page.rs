//! A competition's page in the admin, as its managers and scorers see it: where its players are
//! set and its scores entered (`competition_page.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, TournamentError, TournamentState,
};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{
    TournamentAddresses, reader_as, refuse_unless_managed_or_scored_by, tournament_at_address,
    unless_archived,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// The competition found at `slug` in the tournament found at `address`, now or before, as its
/// page in the admin shows it to the account the reader is signed in to. It names that account and
/// never one the reader chose.
#[derive(Debug)]
pub struct CompetitionPage {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// Where its tournament was asked for, as "2026/ac/spring-open".
    pub address: String,
    /// The website the request came to, as its host is written: a tournament is found on the
    /// website it was made on alone.
    pub website: String,
    /// Where it is found beneath its tournament.
    pub slug: String,
}

/// What kind of competition a page is of, since a knockout's players are fixed once it has a
/// game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagedKind {
    /// A block.
    Block,
    /// A knockout, a losers knockout among them.
    Knockout,
    /// A Swiss.
    Swiss,
    /// A test between two of the tournament's teams.
    Test,
}

impl PagedKind {
    /// The site's word for it: "block", "knockout", "swiss" or "test".
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Knockout => "knockout",
            Self::Swiss => "swiss",
            Self::Test => "test",
        }
    }
}

/// The reader's part in a tournament, which is what a competition's page offers them: both its
/// tabs to a manager, and its scores alone to a scorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadersPart {
    /// A manager of the tournament, or an administrator, who may do whatever a manager may.
    Manager,
    /// A scorer of the tournament.
    Scorer,
}

/// A competition as its page shows it to the reader, and the reader's part in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionAsPaged {
    /// Its id.
    pub id: String,
    /// Its tournament's id, which the rest of the API names it by.
    pub tournament: String,
    /// What it is called.
    pub name: String,
    /// What kind of competition it is.
    pub kind: PagedKind,
    /// Whether its players are set by hand. A losers knockout's are not: they are the losers of a
    /// round of another knockout.
    pub can_set_players: bool,
    /// Where its tournament is found now, as "2026/ac/spring-open".
    pub tournament_address: String,
    /// Where it is found beneath its tournament.
    pub slug: String,
    /// The reader's part in its tournament.
    pub part: ReadersPart,
    /// Whether it has a game in use, which is what a manager comes back to enter more of: its page
    /// opens on its scores then, and on its players until it has one. An archived game counts for
    /// nothing.
    pub has_games: bool,
    /// The tournament's sport, by its code, where it has world rankings, which a competition of it
    /// may count towards. Nothing where it has none.
    pub world_ranking_sport: Option<String>,
    /// The most hoops a game of the sport is played to unless a competition says otherwise.
    pub usual_maximum_hoops: u32,
    /// Whether it is played as Advantage Golf Croquet.
    pub advantage: bool,
}

impl Query for CompetitionPage {
    type Answer = CompetitionAsPaged;
}

/// What showing a competition's page is done by.
pub struct CompetitionPageHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for CompetitionPageHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionPageHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> CompetitionPageHandler<E> {
    /// Showing the pages of the competitions of the tournaments kept in `tournaments`, found by
    /// `addresses`, to the accounts kept in `accounts`, with whether one has a game in use asked of
    /// `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            addresses,
            accounts,
            games,
        }
    }
}

/// Only the tournament's managers and scorers see the page: anybody else is refused with
/// `Tournament.NotAManagerOrScorer`, and asked that before anything else about the tournament, so
/// that somebody with no part in it is told nothing more. An archived tournament is refused with
/// `Tournament.Archived`, a slug the tournament has no competition at with
/// `Tournament.NoSuchCompetition`, and an archived competition with
/// `Tournament.CompetitionArchived`, since it can only be restored. An address no tournament of the
/// website asked has been found at is refused as `UpdateTournament.NoSuchTournament`, and that is
/// asked first of all.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for CompetitionPageHandler<E> {
    type Query = CompetitionPage;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::address` or `Tournament::sport` does, and each
    /// says why it does not.
    async fn handle(&self, query: &CompetitionPage) -> Result<CompetitionAsPaged, Failure> {
        let tournament = tournament_at_address(
            &self.tournaments,
            &*self.addresses,
            &query.website,
            &query.address,
        )
        .await?;
        let reader = reader_as(&self.accounts, &query.account).await?;
        refuse_unless_managed_or_scored_by(&tournament, &reader)?;
        // A manager who also scores is shown both tabs, as a manager is.
        let part = if tournament.may_manage(&reader) {
            ReadersPart::Manager
        } else {
            ReadersPart::Scorer
        };
        unless_archived(&tournament)?;
        let found = tournament
            .competitions()
            .into_iter()
            .find(|competition| competition.reference.slug().as_str() == query.slug)
            .ok_or_else(|| -> Failure {
                Box::new(Refused::new(
                    TournamentError::NoSuchCompetition.code(),
                    "The tournament has no competition at that address.",
                ))
            })?;
        if found.reference.archived() {
            return Err(Box::new(Refused::new(
                TournamentError::CompetitionArchived.code(),
                "An archived competition can only be restored.",
            )));
        }
        let (kind, can_set_players) = match &found.shape {
            CompetitionShape::Block { .. } => (PagedKind::Block, true),
            CompetitionShape::Knockout { losers_of, .. } => {
                (PagedKind::Knockout, losers_of.is_none())
            }
            CompetitionShape::Swiss { .. } => (PagedKind::Swiss, true),
            CompetitionShape::Test { .. } => (PagedKind::Test, true),
        };
        let sport = tournament.sport();
        Ok(CompetitionAsPaged {
            id: found.reference.id().to_string(),
            tournament: tournament.id().to_string(),
            name: found.reference.name().to_string(),
            kind,
            can_set_players,
            tournament_address: tournament.address().to_string(),
            slug: found.reference.slug().to_string(),
            part,
            // A match is started once two players have a game in use between them, so any started
            // is a game in use, in a competition of any kind.
            has_games: self
                .games
                .played_in(tournament.id(), found.reference.id())
                .await?
                .matches_started
                > 0,
            world_ranking_sport: sport.has_world_rankings().then(|| sport.code().to_owned()),
            usual_maximum_hoops: sport.usual_maximum_hoops(),
            advantage: found.rules.advantage,
        })
    }
}
