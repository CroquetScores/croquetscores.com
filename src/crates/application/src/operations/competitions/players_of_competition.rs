//! The players of a competition, as its tournament's managers and scorers list them: a manager to
//! put them in order, withdraw them and remove them, and a scorer to choose who won and who lost a
//! game.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForward;
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::competitions::competition_operations::{competition_of, told_of};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, refuse_unless_managed_or_scored_by, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// The players of the competition `competition` of the tournament `tournament`, the withdrawn
/// among them, in the competition's order, as the account the reader is signed in to lists them.
/// It names that account and never one the reader chose.
#[derive(Debug)]
pub struct PlayersOfCompetition {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

/// One of a competition's players, as its tournament's managers and scorers list them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedCompetitionPlayer {
    /// Their id in the competition.
    pub id: String,
    /// The tournament player they are, by their id.
    pub tournament_player: String,
    /// What the tournament calls the person they are. A bye has no name.
    pub name: String,
    /// What the tournament says they represent, if anything.
    pub representing: Option<String>,
    /// The handicap the tournament says they play off, if any.
    pub handicap: Option<String>,
    /// The name of the flag the tournament says they fly, if any.
    pub flag: Option<String>,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
    /// Whether they have won or lost a game in use, since a player who has cannot be removed. An
    /// archived game counts for nothing.
    pub has_games_in_use: bool,
    /// In a knockout, the player they are drawn to play now, by their id in the competition, so
    /// that a scorer who chooses the winner need not choose the loser. Nobody where the
    /// competition has no draw, or they play nobody yet.
    pub drawn_against: Option<String>,
    /// Whether this is a knockout's bye, which is nobody: its ids are those whose every digit is
    /// 0, and it has no name, since the tournament says nothing of it.
    pub bye: bool,
    /// What they carry forward into the competition, count by count, nothing in a count where they
    /// carry nothing forward in it, rather than 0, so that whatever changes it shows it as it was
    /// left. A bye carries nothing.
    pub carry_forward: CarryForward,
    /// Where they come in the competition, which is what names a bye.
    pub order: i64,
}

impl Query for PlayersOfCompetition {
    type Answer = Vec<ListedCompetitionPlayer>;
}

/// What listing a competition's players is done by.
pub struct PlayersOfCompetitionHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PlayersOfCompetitionHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersOfCompetitionHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PlayersOfCompetitionHandler<E> {
    /// Listing the players of the competitions, kept in `competitions`, of the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
        }
    }
}

/// Every player and bye the competition has, in its order. What the person is, their name and what
/// they represent among it, is the tournament's to say, so that it is said once and not again in
/// every competition; a player the tournament says nothing of has no name to be listed by, and is
/// left out. An archived
/// tournament, and an archived competition, are answered as they were, since reading is not
/// changing.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for PlayersOfCompetitionHandler<E> {
    type Query = PlayersOfCompetition;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Competition::all_players`, `Competition::drawn_against`,
    /// `CompetitionPlayer::is_bye` or `competition_of` does, and each says why it does not.
    async fn handle(
        &self,
        query: &PlayersOfCompetition,
    ) -> Result<Vec<ListedCompetitionPlayer>, Failure> {
        let by = asked_by(&self.accounts, &query.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &query.tournament,
            "PlayersOfCompetition.NoSuchTournament",
        )
        .await?;
        // A scorer lists them too, to choose who won and who lost a game.
        refuse_unless_managed_or_scored_by(&tournament, &by)?;
        let id = CompetitionId::from_str(&query.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        // Asked before the competition is read, since a competition that was never the
        // tournament's would otherwise be read as one with no players.
        let told = told_of(&tournament, &id)?;
        let competition = competition_of(&self.competitions, &id).await?;
        let players = tournament.players();
        let people: HashMap<_, _> = players.iter().map(|player| (player.id(), player)).collect();
        Ok(competition
            .all_players()
            .into_iter()
            .filter_map(|player| {
                if player.is_bye() {
                    return Some(ListedCompetitionPlayer {
                        id: player.id().to_string(),
                        tournament_player: player.tournament_player().to_string(),
                        name: String::new(),
                        representing: None,
                        handicap: None,
                        flag: None,
                        withdrawn: false,
                        has_games_in_use: false,
                        drawn_against: None,
                        bye: true,
                        carry_forward: CarryForward::none(),
                        order: player.order(),
                    });
                }
                let person = people.get(player.tournament_player())?;
                Some(ListedCompetitionPlayer {
                    id: player.id().to_string(),
                    tournament_player: player.tournament_player().to_string(),
                    name: person.name().to_string(),
                    representing: person.representing().map(ToOwned::to_owned),
                    handicap: person.handicap().map(ToOwned::to_owned),
                    flag: person.flag().map(ToString::to_string),
                    withdrawn: player.withdrawn(),
                    has_games_in_use: competition.has_games_in_use(player.id()),
                    drawn_against: competition
                        .drawn_against(player.id(), &told)
                        .map(|other| other.to_string()),
                    bye: false,
                    carry_forward: *player.carry_forward(),
                    order: player.order(),
                })
            })
            .collect())
    }
}
