//! The games of a tournament, as its page lists them to anybody: every game in use, the most
//! recently added first.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::CompetitionGames;
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::public_swiss_of_tournament::PlayerInGame;
use crate::operations::tournaments::public_pages::tournament_for_readers::{
    CompetitionOfTournament, TournamentCommentaries,
};
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, games_of_page, heading_of, player_page_of,
    tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    PeopleOfTournament, TournamentPages,
};

/// The games of the tournament of the website being read found at `address`, now or before, as
/// its page lists them. For anybody, so it names nobody.
#[derive(Debug)]
pub struct GamesOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
}

/// One of a tournament's games, as its page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfTournament {
    /// Who won it, or of a drawn game, who was written first.
    pub winner: PlayerInGame,
    /// The winner's score, as it was typed.
    pub winner_score: String,
    /// Who lost it.
    pub loser: PlayerInGame,
    /// The loser's score, as it was typed.
    pub loser_score: String,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing: withdrawn itself, or played in a block or a
    /// Swiss either player has withdrawn from.
    pub withdrawn: bool,
    /// The competition it was played in.
    pub competition: CompetitionOfTournament,
    /// When it was added, which a correction does not move.
    pub added_at: ReadOnlyDate,
}

/// A tournament as its page lists its games: what every page shows of it, and its games.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentGamesToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Its sport, by its code, as "ac".
    pub sport: String,
    /// The country it is played in, by its code, as "au".
    pub country: String,
    /// The first day it is played, written "2026-03-12".
    pub starts: String,
    /// The last day it is played, written the same way.
    pub finishes: String,
    /// Whether it is played by teams, which have no players' page of their own.
    pub played_by_teams: bool,
    /// Every game in use, the most recently added first.
    pub games: Vec<GameOfTournament>,
}

impl Query for GamesOfTournament {
    type Answer = TournamentGamesToRead;
}

/// What a tournament's games are read by: the read models alone, the tournament, its players and
/// its competitions, and each competition's games, so that it asks the events nothing.
pub struct GamesOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for GamesOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GamesOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl GamesOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, with their
    /// competitions' games kept in `games`, and the notes and the commentaries their section bars
    /// mark kept in `notes` and `commentaries`.
    #[must_use]
    pub fn new(
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        games: Arc<dyn CompetitionGames>,
        notes: Arc<dyn TournamentManagerNotes>,
        commentaries: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            addresses,
            pages,
            games,
            notes,
            commentaries,
        }
    }
}

/// An address no tournament of the website has been found at, or an archived tournament's, is
/// refused as `GamesOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for GamesOfTournamentHandler {
    type Query = GamesOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `games_of_page` does, and it says why it does not.
    async fn handle(&self, query: &GamesOfTournament) -> Result<TournamentGamesToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "GamesOfTournament.NoSuchTournament",
        )
        .await?;
        let address = &tournament.address;
        let people = self.pages.people_of(&tournament.id).await?;
        let who = players_by_id(&people, address);
        let nameless = PlayerInGame {
            address: address.clone(),
            ..PlayerInGame::default()
        };
        let mut games: Vec<GameOfTournament> = Vec::new();
        let in_use = self.pages.competitions_in_use(&tournament.id).await?;
        for (shape, competition, kept) in
            games_of_page(&tournament, &in_use, self.games.as_ref()).await?
        {
            // A test's games name its players by their own ids; any other competition's name its
            // entries, each standing for a player of the tournament.
            let entered: HashMap<&str, &str> = kept
                .entries
                .iter()
                .map(|entry| (entry.id.as_str(), entry.tournament_player_id.as_str()))
                .collect();
            let shown = |written: &str| -> PlayerInGame {
                let player = if shape.kind == "test" {
                    Some(written)
                } else {
                    entered.get(written).copied()
                };
                player
                    .and_then(|player| who.get(player))
                    .map_or_else(|| nameless.clone(), Clone::clone)
            };
            // Only in a block or a Swiss does a player's withdrawing take their games with it: in
            // a knockout each decided a match that stands.
            let withdrawn: HashSet<&str> = if shape.kind == "block" || shape.kind == "swiss" {
                kept.entries
                    .iter()
                    .filter(|entry| entry.withdrawn)
                    .map(|entry| entry.id.as_str())
                    .collect()
            } else {
                HashSet::new()
            };
            for game in &kept.games {
                // A game kept before the moment it was added was recorded has no place in a list
                // ordered by that moment, so it is left out here, though a player's page lists
                // such a game by when it last changed.
                let Some(added_at) = game.added_at else {
                    continue;
                };
                if game.archived {
                    continue;
                }
                games.push(GameOfTournament {
                    winner: shown(&game.winner),
                    winner_score: game.winner_score.clone(),
                    loser: shown(&game.loser),
                    loser_score: game.loser_score.clone(),
                    drawn: game.drawn,
                    withdrawn: game.withdrawn
                        || withdrawn.contains(game.winner.as_str())
                        || withdrawn.contains(game.loser.as_str()),
                    competition: competition.clone(),
                    added_at,
                });
            }
        }
        // The most recently added first, and of games added at the same moment, the one listed
        // later first, so that the list reads back from now.
        games.reverse();
        games.sort_by_key(|game| std::cmp::Reverse(game.added_at.to_millis()));
        Ok(TournamentGamesToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            games,
            sport: tournament.sport,
            country: tournament.country,
            starts: tournament.starts,
            finishes: tournament.finishes,
        })
    }
}

// Every player by their own id, archived ones among them, since a game an archived player played
// is still listed: the tournament's own, and every team's, whose players are known by their team,
// its name standing for what they represent and its flag theirs.
fn players_by_id<'a>(
    people: &'a PeopleOfTournament,
    address: &str,
) -> HashMap<&'a str, PlayerInGame> {
    let mut who: HashMap<&str, PlayerInGame> = HashMap::new();
    for player in &people.players {
        who.insert(
            &player.player_id,
            PlayerInGame {
                player_id: player.player_id.clone(),
                name: player.name.clone(),
                representing: player.representing.clone(),
                handicap: player.handicap.clone(),
                flag: player.flag.clone(),
                address: player_page_of(address, player.slug.as_deref()),
            },
        );
    }
    for team in &people.teams {
        for player in &team.players {
            who.insert(
                &player.player_id,
                PlayerInGame {
                    player_id: player.player_id.clone(),
                    name: player.name.clone(),
                    representing: Some(team.name.clone()),
                    handicap: None,
                    flag: team.flag.clone(),
                    address: player_page_of(address, player.slug.as_deref()),
                },
            );
        }
    }
    who
}
