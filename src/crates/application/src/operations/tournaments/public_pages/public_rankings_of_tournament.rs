//! A tournament's results, as the world rankings are sent them, for anybody to read.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::competition::Side;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::tournaments::value_objects::time_zones::{
    day_in_time_zone, time_zone_of,
};

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GameKept, GamesKept,
};
use crate::operations::tournaments::its_competitions::knockout_play_of_kept::matches_of_kept;
use crate::operations::tournaments::its_competitions::standings_of_block::stand_block;
use crate::operations::tournaments::its_competitions::tournament_rankings::{
    CompetitionToRank, TournamentRankings,
};
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    format_of_page, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The rankings of the tournament of the website being read found at `address`, now or before:
/// its results where it counts towards the world rankings, and why it does not where it does not,
/// rather than a refusal, since the page that says why is as much an answer. For anybody, so it
/// names nobody.
#[derive(Debug)]
pub struct PublicRankingsOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
}

/// One game of a result, each side's score as it was typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfRanking {
    /// The score of the result's winner, who may have lost this game.
    pub winner_score: String,
    /// The score of the result's loser.
    pub loser_score: String,
    /// Whether the result's winner won this game, as they do not always.
    pub won_by_winner: bool,
    /// The day it was added, as "2026-10-03", in the time zone of the place the tournament is
    /// played. A game kept before the day a game was added on was recorded is on the day it last
    /// changed.
    pub day: String,
}

/// What the rankings are sent as one line saying somebody beat somebody: a game of a block, a
/// Swiss or a test, which is one game, or a match of a knockout, which is the games it was played
/// in, the match's winner first in each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultOfRanking {
    /// By their world ranking name, which is their name where none was given.
    pub winner: String,
    /// By their world ranking name too.
    pub loser: String,
    /// In the order they were played.
    pub games: Vec<GameOfRanking>,
}

/// Who won a competition, as the file is told it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WinnerOfRanking {
    /// The player a block places first, by their world ranking name.
    Player(String),
    /// Nobody: a block whose players cannot be told apart for first.
    Nobody,
    /// Not said: a competition that does not place its players itself, whose winner the file can
    /// only guess.
    NotPlaced,
}

/// A competition of the tournament that has a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionOfRanking {
    /// What it is called.
    pub name: String,
    /// Its results, in the order they happened.
    pub results: Vec<ResultOfRanking>,
    /// Who won it, where it places its players itself.
    pub winner: WinnerOfRanking,
}

/// Why a tournament has no rankings, the first that applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyNoRankings {
    /// Its sport is not ranked.
    Sport,
    /// None of its competitions counts towards them, whether because its manager has said so or
    /// because each is played under handicap or allows drawn games.
    NotCounted,
}

/// What is sent of a tournament, or why there is nothing to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rankings {
    /// There are rankings.
    Available {
        /// The competitions with a result, in the tournament's order.
        competitions: Vec<CompetitionOfRanking>,
        /// How many competitions that count the tournament has in use, whether or not they have
        /// a result, since the file names a competition only where there is more than one to tell
        /// apart.
        competition_count: usize,
    },
    /// There are none, for the reason given.
    NotAvailable(WhyNoRankings),
}

/// A tournament's rankings, with what the file says of the tournament.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankingsToRead {
    /// The tournament's name.
    pub name: String,
    /// Where the tournament is found now, as "2026/ac/spring-open".
    pub address: String,
    /// The sport's code, as "ac".
    pub sport: String,
    /// The name of the country it is played in, as "Australia".
    pub country: String,
    /// Whether it is played by teams, whose competitions are tests between them, so that who won
    /// one is not a player's to be.
    pub played_by_teams: bool,
    /// The day it starts, as "2026-10-03".
    pub starts: String,
    /// The day it finishes.
    pub finishes: String,
    /// Its results, or why it has none.
    pub rankings: Rankings,
}

impl Query for PublicRankingsOfTournament {
    type Answer = RankingsToRead;
}

/// The rankings of a tournament, read of the read models alone: the tournament and what it is
/// made of, and its games, a block's winner being worked out of them as the block's own page works
/// out its places, so that the file and the page cannot say two different things.
pub struct PublicRankingsOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    rankings: Arc<dyn TournamentRankings>,
    games: Arc<dyn CompetitionGames>,
}

impl std::fmt::Debug for PublicRankingsOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicRankingsOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicRankingsOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` and `rankings` keep them, with
    /// their competitions' games kept in `games`.
    #[must_use]
    pub fn new(
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        rankings: Arc<dyn TournamentRankings>,
        games: Arc<dyn CompetitionGames>,
    ) -> Self {
        Self {
            addresses,
            pages,
            rankings,
            games,
        }
    }
}

/// An address no tournament of the website has been found at, or an archived tournament's, is
/// refused as `PublicRankingsOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicRankingsOfTournamentHandler {
    type Query = PublicRankingsOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`). Otherwise never in practice: only where
    /// `CompetitionPlayerId::bye`, `TournamentPlayerId::bye` or `matches_of_kept` does, and each
    /// says why it does not, or where the games of a competition asked for are not answered, and
    /// `CompetitionGames::games_kept_of_each` answers every one.
    async fn handle(&self, query: &PublicRankingsOfTournament) -> Result<RankingsToRead, Failure> {
        let page = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicRankingsOfTournament.NoSuchTournament",
        )
        .await?;
        let Some(tournament) = self.rankings.tournament(&page.id).await? else {
            // The page found it, so a gap here is the read models not being whole.
            return Err(format!(
                "The tournament {} has no rankings kept: the read models are to be made again.",
                page.id
            )
            .into());
        };
        let played_by_teams = format_of_page(&page)?.is_team_format();
        let answered = |rankings: Rankings| RankingsToRead {
            name: page.name.clone(),
            address: page.address.clone(),
            sport: page.sport.clone(),
            country: Countries::there_are()
                .find(&page.country)
                .map_or_else(|| page.country.clone(), |country| country.name().to_owned()),
            played_by_teams,
            starts: page.starts.clone(),
            finishes: page.finishes.clone(),
            rankings,
        };
        // A competition counts or not for itself, so a tournament has rankings where its sport
        // does and, unless it has none yet, some competition in use counts.
        let counted: Vec<_> = tournament
            .competitions
            .iter()
            .filter(|competition| competition.world_rankings)
            .collect();
        let sport = Sport::from_str(&page.sport).map_err(as_refusal)?;
        if !sport.counts_towards_world_rankings() {
            return Ok(answered(Rankings::NotAvailable(WhyNoRankings::Sport)));
        }
        if !tournament.competitions.is_empty() && counted.is_empty() {
            return Ok(answered(Rankings::NotAvailable(WhyNoRankings::NotCounted)));
        }

        // The day a game was added is the day where the tournament is played, since that is the
        // day those entering its results kept it by. A game kept before the day a game was added
        // on was recorded falls back to when it last changed, which is never earlier than it truly
        // was.
        let time_zone = time_zone_of(&page.country, tournament.region.as_deref());
        let day_of =
            |game: &GameKept| day_in_time_zone(game.added_at.unwrap_or(game.changed_at), time_zone);

        let ids: Vec<&str> = counted
            .iter()
            .map(|competition| competition.id.as_str())
            .collect();
        let games_of = self.games.games_kept_of_each(&ids).await?;
        let mut competitions = Vec::new();
        for competition in &counted {
            let kept = &games_of[&competition.id];
            // A competition's player by their name, through the tournament player they were
            // entered as; a test names its players by their ids in their teams, which are known
            // as they are.
            let entered: HashMap<&str, &str> = kept
                .entries
                .iter()
                .map(|entry| (entry.id.as_str(), entry.tournament_player_id.as_str()))
                .collect();
            let name_of = |written: &str| {
                let player = entered.get(written).copied().unwrap_or(written);
                tournament.names.get(player).cloned().unwrap_or_default()
            };
            let results = if competition.kind == "knockout" {
                results_of_knockout(kept, &name_of, &day_of)?
            } else {
                results_of_games(kept, &name_of, &day_of)
            };
            if results.is_empty() {
                continue;
            }
            let winner = if competition.kind == "block" {
                winner_of_block(competition, kept, &entered, &tournament.names, &name_of)?
            } else {
                WinnerOfRanking::NotPlaced
            };
            competitions.push(CompetitionOfRanking {
                name: competition.name.clone(),
                results,
                winner,
            });
        }
        Ok(answered(Rankings::Available {
            competitions,
            competition_count: counted.len(),
        }))
    }
}

fn results_of_knockout(
    kept: &GamesKept,
    name_of: &impl Fn(&str) -> String,
    day_of: &impl Fn(&GameKept) -> String,
) -> Result<Vec<ResultOfRanking>, Failure> {
    let mut results = Vec::new();
    let kept_game: HashMap<&str, &GameKept> = kept
        .games
        .iter()
        .map(|game| (game.id.as_str(), game))
        .collect();
    for played in matches_of_kept(kept)? {
        let ([Side::Player(one), Side::Player(other)], Some(first)) =
            (&played.sides, played.games.first())
        else {
            continue;
        };
        // The match's winner where it is decided, and otherwise whoever has won more of what has
        // been played, the first game's winner where they are level.
        let won = |player: &str| {
            played
                .games
                .iter()
                .filter(|game| game.winner().value() == player)
                .count()
        };
        let (one_won, other_won) = (won(one.id().value()), won(other.id().value()));
        let one_wins = match &played.winner {
            Side::Player(winner) => winner.id() == one.id(),
            _ if one_won == other_won => first.winner() == one.id(),
            _ => one_won > other_won,
        };
        let (winner, loser) = if one_wins { (one, other) } else { (other, one) };
        let mut games = Vec::new();
        for game in &played.games {
            // The domain's game knows who played it and not the score, which is the kept one's,
            // found by its id.
            let Some(typed) = kept_game.get(game.id().value()) else {
                return Err(format!(
                    "The game {} of a knockout's draw is not kept.",
                    game.id().value()
                )
                .into());
            };
            let won_by_winner = game.winner() == winner.id();
            let (winner_score, loser_score) = if won_by_winner {
                (&typed.winner_score, &typed.loser_score)
            } else {
                (&typed.loser_score, &typed.winner_score)
            };
            games.push(GameOfRanking {
                winner_score: winner_score.clone(),
                loser_score: loser_score.clone(),
                won_by_winner,
                day: day_of(typed),
            });
        }
        results.push(ResultOfRanking {
            winner: name_of(winner.id().value()),
            loser: name_of(loser.id().value()),
            games,
        });
    }
    Ok(results)
}

fn results_of_games(
    kept: &GamesKept,
    name_of: &impl Fn(&str) -> String,
    day_of: &impl Fn(&GameKept) -> String,
) -> Vec<ResultOfRanking> {
    let mut results = Vec::new();
    // A game of a block, a Swiss or a test is a result of one game.
    for game in kept.games.iter().filter(|game| !game.archived) {
        results.push(ResultOfRanking {
            winner: name_of(&game.winner),
            loser: name_of(&game.loser),
            games: vec![GameOfRanking {
                winner_score: game.winner_score.clone(),
                loser_score: game.loser_score.clone(),
                won_by_winner: true,
                day: day_of(game),
            }],
        });
    }
    results
}

// The player the block places first where only one is, and nobody where players cannot be told
// apart for first, as the block's page does. A block whose rules are not kept yet has no standings
// there, and so no winner here.
fn winner_of_block(
    competition: &CompetitionToRank,
    kept: &GamesKept,
    entered: &HashMap<&str, &str>,
    names: &HashMap<String, String>,
    name_of: &impl Fn(&str) -> String,
) -> Result<WinnerOfRanking, Failure> {
    let standings = match (competition.best_of, &competition.tie_break) {
        (Some(best_of), Some(tie_break)) => Some(stand_block(
            &kept.entries,
            &kept.games,
            best_of,
            TieBreak::from_str(tie_break).map_err(as_refusal)?,
            competition.advantage,
        )?),
        _ => None,
    };
    // A player whose tournament player is not known is left out, as the block's page leaves them
    // out, so that the two name the same winner.
    let first = standings.as_ref().and_then(|standings| {
        standings.ranked.iter().find(|standing| {
            entered
                .get(standing.entry_id.as_str())
                .is_some_and(|player| names.contains_key(*player))
        })
    });
    Ok(match first {
        Some(standing)
            if standing
                .placing
                .as_ref()
                .is_some_and(|placing| placing.place == 1 && !placing.shared) =>
        {
            WinnerOfRanking::Player(name_of(&standing.entry_id))
        }
        _ => WinnerOfRanking::Nobody,
    })
}
