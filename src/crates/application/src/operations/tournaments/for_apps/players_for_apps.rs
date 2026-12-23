//! The players of a competition, for apps (`players_for_apps.feature`): who the competition is, and
//! every player and bye entered in it, in its order, each with their place.
//!
//! Asked of the read models alone, and not of the events: the entries and the byes as the
//! competition's games are kept beside them, and each player's name as the tournament's pages read
//! it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::CompetitionGames;
use crate::operations::tournaments::itself::tournament_contents::{
    CompetitionHead, CompetitionOfApps, TournamentContents,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The players of the competition `competition` of the tournament `tournament`, both by their ids
/// as they are written, of the website being read. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PlayersForApps {
    /// The host of the website being read.
    pub website: String,
    /// The tournament's id.
    pub tournament: String,
    /// The competition's id.
    pub competition: String,
}

/// One player or bye of a competition, as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerForApps {
    /// Where they come in the competition's order, the first being 1, every entry counted, byes
    /// and withdrawn players among them, since a withdrawn player keeps their place in a draw.
    pub place: u32,
    /// Their id in the competition, as it is written: the one whose every digit is 0 for a bye.
    pub id: String,
    /// Whether it is a bye.
    pub bye: bool,
    /// The id the tournament keeps them by, and nothing for a bye, which is nobody.
    pub tournament_player_id: Option<String>,
    /// What the tournament calls them now, and nothing for a bye.
    pub name: Option<String>,
    /// Whether they have withdrawn. A bye never has.
    pub withdrawn: bool,
    /// Their order in the competition, which is what names a bye, every bye having the same id.
    pub order: i64,
}

/// Who the competition is, and its players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayersToTell {
    /// Who the competition is.
    pub competition: CompetitionHead,
    /// Its players and byes, in its order.
    pub players: Vec<PlayerForApps>,
}

impl Query for PlayersForApps {
    type Answer = PlayersToTell;
}

/// Answers `PlayersForApps`. An id that is none is refused as one there is not, as the games of a
/// competition are, and so is an archived tournament or competition.
pub struct PlayersForAppsHandler {
    contents: Arc<dyn TournamentContents>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
}

impl std::fmt::Debug for PlayersForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl PlayersForAppsHandler {
    /// Reads the competition of `contents`, what the tournament calls its players of `pages`, and
    /// its players and byes of `games`.
    #[must_use]
    pub fn new(
        contents: Arc<dyn TournamentContents>,
        pages: Arc<dyn TournamentPages>,
        games: Arc<dyn CompetitionGames>,
    ) -> Self {
        Self {
            contents,
            pages,
            games,
        }
    }
}

#[async_trait]
impl QueryHandler for PlayersForAppsHandler {
    type Query = PlayersForApps;

    /// Answers the query.
    ///
    /// # Errors
    ///
    /// `PlayersForApps.NoSuchTournament` and `PlayersForApps.NoSuchCompetition`, and a read
    /// model's own failure.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `CompetitionPlayerId::bye` does, and it says why it does not.
    async fn handle(&self, query: &PlayersForApps) -> Result<PlayersToTell, Failure> {
        let head = match self
            .contents
            .competition(&query.website, &query.tournament, &query.competition)
            .await?
        {
            CompetitionOfApps::NoTournament => {
                return Err(as_refusal("PlayersForApps.NoSuchTournament").into());
            }
            CompetitionOfApps::NoCompetition => {
                return Err(as_refusal("PlayersForApps.NoSuchCompetition").into());
            }
            CompetitionOfApps::Competition { head, .. } => head,
        };
        let kept = self.games.games_kept(&head.id).await?;
        let names = self.pages.names_of_players(&query.tournament).await?;
        let bye = CompetitionPlayerId::bye().to_string();
        // Players and byes are kept apart, each in the competition's order, and are told as one
        // list in that order, as the competition puts them.
        let mut players: Vec<PlayerForApps> = kept
            .entries
            .iter()
            .map(|entry| PlayerForApps {
                place: 0,
                id: entry.id.clone(),
                bye: false,
                tournament_player_id: Some(entry.tournament_player_id.clone()),
                name: names.get(&entry.tournament_player_id).cloned(),
                withdrawn: entry.withdrawn,
                order: entry.order,
            })
            .chain(kept.byes.iter().map(|order| PlayerForApps {
                place: 0,
                id: bye.clone(),
                bye: true,
                tournament_player_id: None,
                name: None,
                withdrawn: false,
                order: *order,
            }))
            .collect();
        players.sort_by_key(|player| player.order);
        for (place, player) in (1..).zip(players.iter_mut()) {
            player.place = place;
        }
        Ok(PlayersToTell {
            competition: head,
            players,
        })
    }
}
