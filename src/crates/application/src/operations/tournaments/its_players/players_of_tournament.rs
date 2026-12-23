//! The players of a tournament, as a manager lists them: to find one, correct them, put them in
//! order, archive them and restore them.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::managed_or_ranked_by;
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// The players of the tournament `tournament`, archived ones among them, in the tournament's
/// order, as the account the reader is signed in to lists them. It names that account and never
/// one the reader chose.
#[derive(Debug)]
pub struct PlayersOfTournament {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

/// One of a tournament's players, as a manager lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPlayer {
    /// Their id, which is what every request about them names them by.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// The club, region or country they play for, if any.
    pub representing: Option<String>,
    /// Their handicap as it was written, if any.
    pub handicap: Option<String>,
    /// The name of the flag they fly, if any.
    pub flag: Option<String>,
    /// The name the world rankings know them by, if any.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player they are tied to, if any, so that whatever
    /// changes them can say it again.
    pub world_ranking_player_id: Option<String>,
    /// Whether they are archived.
    pub archived: bool,
    /// Whether they have played any game in use, as the application's games say, since a player
    /// who has cannot be archived.
    pub has_played: bool,
    /// The names of the competitions they are in, in the tournament's order, archived ones among
    /// them, since archiving the player removes them from each.
    pub competitions: Vec<String>,
}

impl Query for PlayersOfTournament {
    type Answer = Vec<ListedPlayer>;
}

/// What listing a tournament's players is done by.
pub struct PlayersOfTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PlayersOfTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PlayersOfTournamentHandler<E> {
    /// Listing the players of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, with who is in each of the competitions kept in `competitions`, and whether
    /// each player has played asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
            games,
        }
    }
}

/// Every player the tournament has, in its order, the archived after those in use. An archived
/// tournament's players are answered as any tournament's are, since reading them is not changing
/// them. Only its managers, an administrator and a world ranking officer of its sport may ask: an
/// officer changes its players' world ranking names, and finds them here.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for PlayersOfTournamentHandler<E> {
    type Query = PlayersOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `managed_or_ranked_by` does, and it says why it does not.
    async fn handle(&self, query: &PlayersOfTournament) -> Result<Vec<ListedPlayer>, Failure> {
        let tournament = managed_or_ranked_by(
            &self.tournaments,
            &self.accounts,
            &query.account,
            &query.tournament,
            "PlayersOfTournament.NoSuchTournament",
        )
        .await?;
        // Who is in a competition is the competition's to say, not the tournament's, so each is
        // asked once, in the tournament's order. A competition's stream begins with the first
        // thing done to it, so one with none has nobody in it.
        let mut entered: Vec<(String, HashSet<TournamentPlayerId>)> = Vec::new();
        for found in tournament.competitions() {
            let players = match self.competitions.load(found.reference.id()).await? {
                Some(kept) => Competition::from(kept)
                    .players()
                    .into_iter()
                    .map(|player| player.tournament_player().clone())
                    .collect(),
                None => HashSet::new(),
            };
            entered.push((found.reference.name().to_string(), players));
        }
        // Asked of the games, as archiving a player asks, so that a list offering to archive a
        // player offers it only where it would be done. Asked once for the whole tournament, since
        // each asking reads every competition.
        let played = self.games.players_who_have_played(tournament.id()).await?;
        Ok(tournament
            .players()
            .into_iter()
            .map(|player| ListedPlayer {
                id: player.id().to_string(),
                name: player.name().to_string(),
                representing: player.representing().map(ToOwned::to_owned),
                handicap: player.handicap().map(ToOwned::to_owned),
                flag: player.flag().map(ToString::to_string),
                world_ranking_name: player.world_ranking_name().map(ToString::to_string),
                world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
                archived: player.archived(),
                has_played: played.contains(player.id()),
                competitions: entered
                    .iter()
                    .filter(|(_, players)| players.contains(player.id()))
                    .map(|(name, _)| name.clone())
                    .collect(),
            })
            .collect())
    }
}
