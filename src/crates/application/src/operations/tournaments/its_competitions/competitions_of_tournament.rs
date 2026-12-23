//! The competitions of a tournament, as its managers and scorers list them: a manager to put them
//! in order, archive and restore them, and change one starting from what it is; a scorer to find
//! the one whose scores they are entering.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, Tournament, TournamentError, TournamentState,
};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// The competitions of the tournament `tournament`, in the tournament's order, as the account the
/// reader is signed in to lists them: every one, archived ones among them, to a manager, and those
/// in use alone to a scorer. It names that account and never one the reader chose.
#[derive(Debug)]
pub struct CompetitionsOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

/// One of a tournament's competitions, as its managers and scorers list them, with its shape, so
/// that a change to it can start from what it is.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a competition as a list shows it, a field to what it says"
)]
pub struct ListedCompetition {
    /// Its id, which is what every request about it names it by.
    pub id: String,
    /// What it is called: a test as the tournament calls it now, from its teams' short names.
    pub name: String,
    /// Where it is found under the tournament.
    pub slug: String,
    /// Whether it is archived.
    pub archived: bool,
    /// Whether it is played under handicap.
    pub handicap: bool,
    /// Whether a game in it can be drawn.
    pub draws_allowed: bool,
    /// Whether its results count towards the world rankings.
    pub world_rankings: bool,
    /// The most hoops a game is played to, or nothing where there is no most.
    pub maximum_hoops: Option<f64>,
    /// Whether it is played as Advantage Golf Croquet.
    pub advantage: bool,
    /// What kind it is, with what that kind has besides.
    pub kind: ListedKind,
}

/// What each kind of competition is answered with besides what every competition is.
#[derive(Debug, Clone, PartialEq)]
pub enum ListedKind {
    /// A block.
    Block {
        /// What each match is the best of.
        best_of: u64,
        /// How many matches each two players play.
        rounds: u64,
        /// How its players level on matches won are told apart, by code.
        tie_break: String,
    },
    /// A Swiss.
    Swiss {
        /// What each match is the best of.
        best_of: u64,
    },
    /// A knockout.
    Knockout {
        /// How many places its draw has.
        places: u64,
        /// What each round is the best of, the first round first.
        rounds: Vec<u64>,
        /// Whether its players are set by hand, which a losers knockout's are not: they are the
        /// losers of a round of another knockout.
        can_set_players: bool,
        /// The knockout and round it takes losers from, where it does.
        losers_of: Option<ListedLosersOf>,
    },
    /// A test between two of the tournament's teams.
    Test {
        /// What each match is the best of.
        best_of: u64,
        /// The two teams it is between, the first first.
        teams: Vec<ListedTestTeam>,
        /// The day it starts on, as "2026-10-03".
        starts: String,
        /// The day it finishes on, as the start is.
        finishes: String,
        /// How many matches it is expected to have.
        expected_matches: u64,
        /// Its group, where it is in one.
        group: Option<String>,
        /// Whether it has any match started, as the application's games say, since a test that
        /// has keeps its teams.
        has_games: bool,
    },
}

/// The knockout and round a losers knockout takes its losers from.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedLosersOf {
    /// The knockout, as its id is written.
    pub competition: String,
    /// The round, the first being 0, as it was kept.
    pub round: f64,
}

/// One of the two teams a test is between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTestTeam {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What its tests are called by.
    pub short_name: String,
}

impl Query for CompetitionsOfTournament {
    type Answer = Vec<ListedCompetition>;
}

/// What listing a tournament's competitions is done by.
pub struct CompetitionsOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for CompetitionsOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionsOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> CompetitionsOfTournamentHandler<E> {
    /// Listing the competitions of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, with whether a test has a match started asked of `games`.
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

// The day `moment` falls on in UTC, written as "2026-10-03".
fn day_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// The teams `first` and `second` of `tournament`, the first first, leaving out one it does not
// have, which the tournament does not allow but a list is no place to refuse it.
fn test_teams(
    tournament: &Tournament,
    first: &croquetscores_domain::tournaments::team::TeamId,
    second: &croquetscores_domain::tournaments::team::TeamId,
) -> Vec<ListedTestTeam> {
    [first, second]
        .into_iter()
        .filter_map(|id| tournament.teams().into_iter().find(|team| team.id() == id))
        .map(|team| ListedTestTeam {
            id: team.id().to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
        })
        .collect()
}

/// Every competition the tournament has, in its order, to one of its managers, and those in use
/// alone to one of its scorers, since an archived one is set aside and has no scores to enter.
/// Nobody else has anything to do with its competitions, and is refused with
/// `Tournament.NotAManager`. An archived tournament is answered as it was, since reading it is not
/// changing it. What has been played in each test is asked of the games, one test after another.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for CompetitionsOfTournamentHandler<E> {
    type Query = CompetitionsOfTournament;

    async fn handle(
        &self,
        query: &CompetitionsOfTournament,
    ) -> Result<Vec<ListedCompetition>, Failure> {
        let by = asked_by(&self.accounts, &query.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &query.tournament,
            "CompetitionsOfTournament.NoSuchTournament",
        )
        .await?;
        let manages = tournament.may_manage(&by);
        if !manages && !tournament.scores(by.account()) {
            return Err(Box::new(Refused::new(
                TournamentError::NotAManager.code(),
                "Only a manager or a scorer of the tournament can ask for this.",
            )));
        }
        let mut listed = Vec::new();
        for competition in tournament.competitions() {
            let reference = &competition.reference;
            if reference.archived() && !manages {
                continue;
            }
            let kind = match &competition.shape {
                CompetitionShape::Block {
                    best_of,
                    rounds,
                    tie_break,
                } => ListedKind::Block {
                    best_of: best_of.count(),
                    rounds: rounds.count(),
                    tie_break: tie_break.code().to_owned(),
                },
                CompetitionShape::Swiss { best_of } => ListedKind::Swiss {
                    best_of: best_of.count(),
                },
                CompetitionShape::Knockout { draw, losers_of } => ListedKind::Knockout {
                    places: draw.places(),
                    rounds: draw.rounds().iter().map(|round| round.count()).collect(),
                    can_set_players: losers_of.is_none(),
                    losers_of: losers_of.as_ref().map(|taking| ListedLosersOf {
                        competition: taking.competition_id.to_string(),
                        round: taking.round,
                    }),
                },
                CompetitionShape::Test {
                    first_team,
                    second_team,
                    starts,
                    finishes,
                    expected_matches,
                    best_of,
                    group,
                } => ListedKind::Test {
                    best_of: best_of.count(),
                    teams: test_teams(&tournament, first_team, second_team),
                    starts: day_of(*starts),
                    finishes: day_of(*finishes),
                    expected_matches: expected_matches.count(),
                    group: group.as_ref().map(|group| group.as_str().to_owned()),
                    // A match started, and not any game kept, which is what correcting its
                    // Advantage asks: an archived game counts for nothing here, and a test with
                    // only those can still change its teams.
                    has_games: self
                        .games
                        .played_in(tournament.id(), reference.id())
                        .await?
                        .matches_started
                        > 0,
                },
            };
            listed.push(ListedCompetition {
                id: reference.id().to_string(),
                name: reference.name().to_string(),
                slug: reference.slug().to_string(),
                archived: reference.archived(),
                handicap: competition.rules.handicap,
                draws_allowed: competition.rules.draws_allowed,
                world_rankings: competition.rules.world_rankings,
                maximum_hoops: competition.rules.maximum_hoops,
                advantage: competition.rules.advantage,
                kind,
            });
        }
        Ok(listed)
    }
}
