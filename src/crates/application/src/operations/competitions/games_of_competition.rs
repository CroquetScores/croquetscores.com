//! The games of a competition, as its tournament's managers and scorers list them: to see what has
//! been played, and to archive, restore, withdraw and correct a score.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::ScoringFraction;
use croquetscores_domain::tournaments::competition::{
    CompetitionId, CompetitionPlayerId, CompetitionState,
};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::competitions::competition_operations::{competition_of, rules_of, told_of};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, refuse_unless_managed_or_scored_by, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// The games of the competition `competition` of the tournament `tournament`, archived ones among
/// them, in the order they were added, as the account the reader is signed in to lists them. It
/// names that account and never one the reader chose.
#[derive(Debug)]
pub struct GamesOfCompetition {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

/// One of a competition's games, as its tournament's managers and scorers list them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a game as a list shows it, a field to what it says"
)]
pub struct ListedGame {
    /// Its id.
    pub id: String,
    /// What the tournament, or in a test the winner's team, calls the winner now.
    pub winner: String,
    /// The winner, by their id in the competition, for choosing them again.
    pub winner_id: String,
    /// The winner's score as it is kept, as "26tp".
    pub winner_score: String,
    /// What the tournament, or in a test the loser's team, calls the loser now.
    pub loser: String,
    /// The loser, by their id in the competition, for choosing them again.
    pub loser_id: String,
    /// The loser's score as it is kept.
    pub loser_score: String,
    /// In an Advantage competition, the hoops and the target each side was entered as, read back
    /// from how the game keeps its scores, so that a correction begins on what was typed and not
    /// on a percentage. Nothing for a game that is kept as points.
    pub winner_hoops: Option<u64>,
    /// The winner's target, as `winner_hoops` is read.
    pub winner_target: Option<u64>,
    /// The loser's hoops, as `winner_hoops` is read.
    pub loser_hoops: Option<u64>,
    /// The loser's target, as `winner_hoops` is read.
    pub loser_target: Option<u64>,
    /// In an Advantage competition, whether the winner was declared by a "w", which decides a game
    /// on equal fractions.
    pub winner_won: Option<bool>,
    /// Whether it is archived.
    pub archived: bool,
    /// Whether it could be archived now, as the competition would say.
    pub archivable: bool,
    /// Whether it was withdrawn, which a manager reverses here. A withdrawn player's games count
    /// for nothing too, but that is the player's state, said where the players are listed, and not
    /// this.
    pub withdrawn: bool,
    /// Whether it could be withdrawn now, as the competition would say.
    pub withdrawable: bool,
    /// Whether it could be corrected to other players now, as the competition would say.
    pub players_changeable: bool,
    /// In a test, the team the winner plays for, by its id, so that a list can set each team's
    /// players on its side whoever won; nothing elsewhere.
    pub winner_team: Option<String>,
    /// In a test, the team the loser plays for, by its id.
    pub loser_team: Option<String>,
}

impl Query for GamesOfCompetition {
    type Answer = Vec<ListedGame>;
}

/// What listing a competition's games is done by.
pub struct GamesOfCompetitionHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for GamesOfCompetitionHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GamesOfCompetitionHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> GamesOfCompetitionHandler<E> {
    /// Listing the games of the competitions, kept in `competitions`, of the tournaments kept in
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

// Who a game's player is, as the tournament says: what they are called now, and in a test the team
// they play for.
struct Person {
    name: String,
    team: Option<String>,
}

/// Every game the competition has, in the order it was added. Who played it is the tournament's to
/// say, so that a name corrected there is corrected in every game; whether it could be archived,
/// withdrawn or given other players is the competition's. An archived tournament, and an archived
/// competition, are answered as they were, since reading is not changing.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for GamesOfCompetitionHandler<E> {
    type Query = GamesOfCompetition;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Competition::all_players`, `Competition::can_be_archived`,
    /// `Competition::players_can_be_changed` or `competition_of` does, and each says why it does
    /// not.
    async fn handle(&self, query: &GamesOfCompetition) -> Result<Vec<ListedGame>, Failure> {
        let by = asked_by(&self.accounts, &query.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &query.tournament,
            "GamesOfCompetition.NoSuchTournament",
        )
        .await?;
        // A scorer lists them too, to keep the scores they enter.
        refuse_unless_managed_or_scored_by(&tournament, &by)?;
        let id = CompetitionId::from_str(&query.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        // Asked before the competition is read, since a competition that was never the
        // tournament's would otherwise be read as one with no games.
        let told = told_of(&tournament, &id)?;
        let advantage = rules_of(&tournament, &id)?.advantage;
        let competition = competition_of(&self.competitions, &id).await?;
        let names: HashMap<_, _> = tournament
            .players()
            .into_iter()
            .map(|player| (player.id().clone(), player.name().to_string()))
            .collect();
        let mut people: HashMap<CompetitionPlayerId, Person> = competition
            .all_players()
            .into_iter()
            .map(|player| {
                let name = names
                    .get(player.tournament_player())
                    .cloned()
                    .unwrap_or_default();
                (player.id().clone(), Person { name, team: None })
            })
            .collect();
        // A test's games are between its teams' players, each by what their team calls them now.
        for team in tournament.teams() {
            for player in team.players() {
                people.insert(
                    CompetitionPlayerId::from(player.id()),
                    Person {
                        name: player.name().to_string(),
                        team: Some(team.id().to_string()),
                    },
                );
            }
        }
        Ok(competition
            .games()
            .iter()
            .map(|game| {
                let winner_score = game.winner_score().to_string();
                let loser_score = game.loser_score().to_string();
                // Only an Advantage competition's games are kept as scoring fractions. A score
                // typed in any other that happens to look like one is the scorer's own text, and
                // no hoops or target.
                let fraction = |score: &str| {
                    if advantage {
                        ScoringFraction::from_str(score).ok()
                    } else {
                        None
                    }
                };
                let winner_fraction = fraction(&winner_score);
                let loser_fraction = fraction(&loser_score);
                // A player since removed, whose archived game is still listed, is somebody the
                // competition and the tournament no longer say anything of, so has no name.
                let winner = people.get(game.winner());
                let loser = people.get(game.loser());
                ListedGame {
                    id: game.id().to_string(),
                    winner: winner.map_or_else(Default::default, |one| one.name.clone()),
                    winner_id: game.winner().to_string(),
                    winner_score,
                    loser: loser.map_or_else(Default::default, |one| one.name.clone()),
                    loser_id: game.loser().to_string(),
                    loser_score,
                    winner_hoops: winner_fraction.as_ref().map(ScoringFraction::hoops),
                    winner_target: winner_fraction.as_ref().map(ScoringFraction::target),
                    loser_hoops: loser_fraction.as_ref().map(ScoringFraction::hoops),
                    loser_target: loser_fraction.as_ref().map(ScoringFraction::target),
                    winner_won: winner_fraction.as_ref().map(ScoringFraction::won),
                    archived: game.archived(),
                    archivable: competition.can_be_archived(game.id(), &told),
                    withdrawn: game.withdrawn(),
                    withdrawable: competition.can_be_withdrawn(game.id(), &told),
                    players_changeable: competition.players_can_be_changed(game.id(), &told),
                    winner_team: winner.and_then(|one| one.team.clone()),
                    loser_team: loser.and_then(|one| one.team.clone()),
                }
            })
            .collect())
    }
}
