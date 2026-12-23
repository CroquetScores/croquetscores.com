//! The players of one of a tournament's teams, as a manager lists them: to find one, correct them,
//! put them in order, archive them and restore them.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::managed_or_ranked_by;
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// The players of the team `team` of the tournament `tournament`, archived ones among them, in the
/// team's order, as the account the reader is signed in to lists them. It names that account and
/// never one the reader chose.
#[derive(Debug)]
pub struct PlayersOfTeam {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
}

/// A player in one of a tournament's teams, as a manager lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTeamPlayer {
    /// Their id, which is what every request about them names them by.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// The name the world rankings know them by, if any.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player they are tied to, if any, so that whatever
    /// changes them can say it again.
    pub world_ranking_player_id: Option<String>,
    /// Whether they are archived.
    pub archived: bool,
    /// Whether they have played any game in use in the tournament's tests, as the application's
    /// games say, since a player who has cannot be archived.
    pub has_played: bool,
}

impl Query for PlayersOfTeam {
    type Answer = Vec<ListedTeamPlayer>;
}

/// What listing a team's players is done by.
pub struct PlayersOfTeamHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PlayersOfTeamHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersOfTeamHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PlayersOfTeamHandler<E> {
    /// Listing the players of the teams of the tournaments kept in `tournaments`, as the accounts
    /// kept in `accounts` ask, with whether each has played asked of `games`.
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

/// Every player the team has, in its order, the archived after those in use. An archived team's
/// players are answered as any team's are, and so are an archived tournament's, since reading them
/// is not changing them. Only its managers, an administrator and a world ranking officer of its
/// sport may ask: an officer changes its team players' world ranking names, and finds them here.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for PlayersOfTeamHandler<E> {
    type Query = PlayersOfTeam;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `managed_or_ranked_by` does, and it says why it does not.
    async fn handle(&self, query: &PlayersOfTeam) -> Result<Vec<ListedTeamPlayer>, Failure> {
        let tournament = managed_or_ranked_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "PlayersOfTeam.NoSuchTournament",
        )
        .await?;
        let id = TeamId::from_str(&query.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        let team = tournament
            .teams()
            .into_iter()
            .find(|team| team.id() == &id)
            .ok_or_else(|| {
                Refused::new("Tournament.NoSuchTeam", "The tournament has no such team.")
            })?;
        // Asked of the games, as archiving a player asks, so that a list offering to archive a
        // player offers it only where it would be done. Asked once for the whole team, since each
        // asking reads every test.
        let played = self
            .games
            .team_players_who_have_played(tournament.id())
            .await?;
        Ok(team
            .players()
            .into_iter()
            .map(|player| ListedTeamPlayer {
                id: player.id().to_string(),
                name: player.name().to_string(),
                world_ranking_name: player.world_ranking_name().map(ToString::to_string),
                world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
                archived: player.archived(),
                has_played: played.contains(player.id()),
            })
            .collect())
    }
}
