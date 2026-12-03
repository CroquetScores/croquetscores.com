//! Whether games have been played, which some of what can be done to a tournament depends on and
//! the tournament does not know: games are played in its competitions. Each answer is yes or no, a
//! count, or the players who have played. What to do about it is the tournament's to say.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, TestPlayed, TournamentId, TournamentState,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;

/// What the application asks of the games its tournaments' competitions keep.
#[async_trait]
pub trait Games: Send + Sync + 'static {
    /// Whether `player` has played any game in use in `tournament`.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has_played(
        &self,
        tournament: &TournamentId,
        player: &TournamentPlayerId,
    ) -> Result<bool, Failure>;

    /// Whether changing the knockout `competition` of `tournament` to a draw of `draw`'s shape
    /// moves a player who has played in it. Only a change to its places does.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn moves_a_player_who_has_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
        draw: &KnockoutDraw,
    ) -> Result<bool, Failure>;

    /// Whether the player of a team `player` has played any game in use in any of the tests of
    /// `tournament`.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn team_player_has_played(
        &self,
        tournament: &TournamentId,
        player: &TeamPlayerId,
    ) -> Result<bool, Failure>;

    /// Every player of a team who has played any game in use in any of the tests of `tournament`,
    /// asked at once, so that a list of a team's players reads the tests once rather than once for
    /// each player.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn team_players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<HashSet<TeamPlayerId>, Failure>;

    /// Whether the competition `competition` of `tournament` has any game kept, not only one in
    /// use: an archived game counts, since it can be restored, and so does a withdrawn one.
    /// Whether a competition may be switched to or from Advantage turns on it, since a game of one
    /// is kept as a scoring fraction and a game of the other as typed points.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has_any_in(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<bool, Failure>;

    /// What has been played in the test `test` of `tournament`: how many of its matches have
    /// started, the most games any two of its players have played, and whether it has any game
    /// kept.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn played_in(
        &self,
        tournament: &TournamentId,
        test: &CompetitionId,
    ) -> Result<TestPlayed, Failure>;
}

/// The application's games: the ones its tournaments' competitions keep, archived competitions
/// among them, tests among them, each read from its own events. Only the games in use count, since
/// an archived game counts for nothing anywhere games are counted.
pub struct GamesKeptByCompetitions<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> GamesKeptByCompetitions<E> {
    /// The games of the competitions kept in `competitions`, of the tournaments kept in
    /// `tournaments`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
    ) -> Self {
        Self {
            tournaments,
            competitions,
        }
    }

    async fn competition(&self, id: &CompetitionId) -> Result<Option<Competition>, Failure> {
        Ok(self.competitions.load(id).await?.map(Competition::from))
    }

    // Every competition of `tournament` that has had anything done to it: a competition's stream
    // begins with the first thing done to it, not when the tournament adds it, and one with none
    // has no games.
    async fn competitions_of(
        &self,
        tournament: &TournamentId,
    ) -> Result<Vec<Competition>, Failure> {
        let Some(found) = self.tournaments.load(tournament).await? else {
            return Ok(Vec::new());
        };
        let mut kept = Vec::new();
        for competition in found.competitions() {
            if let Some(loaded) = self.competition(competition.reference.id()).await? {
                kept.push(loaded);
            }
        }
        Ok(kept)
    }

    // The tournament's tests alone, archived ones among them, since only a test names its players
    // by their ids in their teams.
    async fn tests_of(&self, tournament: &TournamentId) -> Result<Vec<Competition>, Failure> {
        let Some(found) = self.tournaments.load(tournament).await? else {
            return Ok(Vec::new());
        };
        let mut kept = Vec::new();
        for competition in found.competitions() {
            if matches!(competition.shape, CompetitionShape::Test { .. })
                && let Some(loaded) = self.competition(competition.reference.id()).await?
            {
                kept.push(loaded);
            }
        }
        Ok(kept)
    }
}

/// What has been played in `competition`, a test: a match is started once its two players have a
/// game in use, and its games are those between them, whichever of them won. Whether it has any
/// game counts every game kept, archived or withdrawn, as whether it may change Advantage asks.
fn played_in_test(competition: Option<&Competition>) -> TestPlayed {
    let mut matches: HashMap<(String, String), u64> = HashMap::new();
    for game in competition.map(Competition::games).unwrap_or_default() {
        if game.archived() {
            continue;
        }
        let (winner, loser) = (game.winner().value(), game.loser().value());
        let pair = if winner < loser {
            (winner.to_owned(), loser.to_owned())
        } else {
            (loser.to_owned(), winner.to_owned())
        };
        *matches.entry(pair).or_default() += 1;
    }
    TestPlayed {
        matches_started: matches.len() as u64,
        most_games_between_two: matches.values().copied().max().unwrap_or(0),
        has_games: competition.is_some_and(|kept| !kept.games().is_empty()),
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> Games for GamesKeptByCompetitions<E> {
    async fn has_played(
        &self,
        tournament: &TournamentId,
        player: &TournamentPlayerId,
    ) -> Result<bool, Failure> {
        Ok(self
            .competitions_of(tournament)
            .await?
            .iter()
            .any(|competition| {
                competition.players().iter().any(|entered| {
                    entered.tournament_player() == player
                        && competition.has_games_in_use(entered.id())
                })
            }))
    }

    // A knockout's places are fixed once it has a game in use, so a change to the places of one
    // that has one moves a player who has played. Where the knockout is not found there is no draw
    // to move anybody in, and the tournament refuses the change for it.
    async fn moves_a_player_who_has_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
        draw: &KnockoutDraw,
    ) -> Result<bool, Failure> {
        let Some(found) = self.tournaments.load(tournament).await? else {
            return Ok(false);
        };
        let places_change = found.competitions().iter().any(|each| {
            each.reference.id() == competition
                && matches!(
                    &each.shape,
                    CompetitionShape::Knockout { draw: now, .. } if now.places() != draw.places()
                )
        });
        if !places_change {
            return Ok(false);
        }
        Ok(self
            .competition(competition)
            .await?
            .is_some_and(|kept| kept.games().iter().any(|game| !game.archived())))
    }

    // A test names its players by their ids in their teams, so a game of theirs is found by that
    // id alone.
    async fn team_player_has_played(
        &self,
        tournament: &TournamentId,
        player: &TeamPlayerId,
    ) -> Result<bool, Failure> {
        Ok(self
            .tests_of(tournament)
            .await?
            .iter()
            .flat_map(Competition::games)
            .any(|game| {
                !game.archived()
                    && (game.winner().value() == player.value()
                        || game.loser().value() == player.value())
            }))
    }

    // Read from the tests' games, as a single player's are. A test names its players by their ids
    // in their teams, so each id is read as one; one that is not is no player of a team's.
    async fn team_players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<HashSet<TeamPlayerId>, Failure> {
        Ok(self
            .tests_of(tournament)
            .await?
            .iter()
            .flat_map(Competition::games)
            .filter(|game| !game.archived())
            .flat_map(|game| [game.winner().value(), game.loser().value()])
            .filter_map(|written| TeamPlayerId::read(written).ok())
            .collect())
    }

    async fn has_any_in(
        &self,
        _tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<bool, Failure> {
        Ok(self
            .competition(competition)
            .await?
            .is_some_and(|kept| !kept.games().is_empty()))
    }

    async fn played_in(
        &self,
        _tournament: &TournamentId,
        test: &CompetitionId,
    ) -> Result<TestPlayed, Failure> {
        Ok(played_in_test(self.competition(test).await?.as_ref()))
    }
}
