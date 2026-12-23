//! The standings of a block or a Swiss, for the apps, as the pages of the site show them
//! (`standings_for_apps.feature`).

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_standings::CompetitionStandings;
use crate::operations::tournaments::itself::tournament_contents::{
    CompetitionHead, CompetitionOfApps, TournamentContents,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The standings of the competition `competition` of the tournament `tournament`, both by id, of
/// the website being read, as its page shows them: for a block or a Swiss. For anybody, so it
/// names nobody.
#[derive(Debug)]
pub struct StandingsForApps {
    /// The host of the website being read.
    pub website: String,
    /// The tournament's id, as it is written.
    pub tournament: String,
    /// The competition's id, as it is written.
    pub competition: String,
}

/// One player's line of the standings of a block or a Swiss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingForApps {
    /// What the tournament keeps them by, which never changes.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// Whether they have withdrawn from the competition.
    pub withdrawn: bool,
    /// Matches decided in a block, and games played in a Swiss.
    pub played: i64,
    /// Matches won in a block, and games won in a Swiss.
    pub won: i64,
    /// Matches lost, in a block only.
    pub lost: Option<i64>,
    /// Games won, in a block only, where `won` counts matches.
    pub games_won: Option<i64>,
    /// Games won less games lost, in a block only.
    pub net_games: Option<i64>,
    /// Hoops scored less hoops scored against, or the same of the percentage in Advantage Golf
    /// Croquet.
    pub net_hoops: i64,
    /// Their place, the first being 1, or nothing where they have none.
    pub position: Option<i64>,
    /// Whether others share that place with them, as the site marks it "=2".
    pub shared: bool,
    /// The row of the block's grid they are in, the first being 1, in a block only. It is counted
    /// down the players as the block's page lists them, and is not the order the competition
    /// keeps, which is spaced apart and spaced out again when there is no room, so would change
    /// while no row had. A Swiss's page lists its players ranked, so has no grid to match.
    pub display_order: Option<i64>,
}

/// The standings of a competition, as its page shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingsToTell {
    /// Who the competition is.
    pub competition: CompetitionHead,
    /// In the order of the places, those who have withdrawn last.
    pub standings: Vec<StandingForApps>,
}

impl Query for StandingsForApps {
    type Answer = StandingsToTell;
}

/// The standings of a block or a Swiss as the pages of the site show them, which are read of the
/// same rows those pages read, so that the two cannot say different things of one competition.
pub struct StandingsForAppsHandler {
    contents: Arc<dyn TournamentContents>,
    pages: Arc<dyn TournamentPages>,
    standings: Arc<dyn CompetitionStandings>,
}

impl std::fmt::Debug for StandingsForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StandingsForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl StandingsForAppsHandler {
    /// Finding the competition in `contents`, its players' names in `pages`, and its standings in
    /// `standings`.
    #[must_use]
    pub fn new(
        contents: Arc<dyn TournamentContents>,
        pages: Arc<dyn TournamentPages>,
        standings: Arc<dyn CompetitionStandings>,
    ) -> Self {
        Self {
            contents,
            pages,
            standings,
        }
    }
}

fn refused(code: &'static str, sentence: &'static str) -> Failure {
    Box::new(Refused::new(code, sentence))
}

/// A tournament the website has not got in use is refused as `StandingsForApps.NoSuchTournament`,
/// a competition it has not got in use as `StandingsForApps.NoSuchCompetition`, and a knockout or
/// a test, which have no standings, as `StandingsForApps.NoStandings`.
#[async_trait]
impl QueryHandler for StandingsForAppsHandler {
    type Query = StandingsForApps;

    async fn handle(&self, query: &StandingsForApps) -> Result<StandingsToTell, Failure> {
        let head = match self
            .contents
            .competition(&query.website, &query.tournament, &query.competition)
            .await?
        {
            CompetitionOfApps::NoTournament => {
                return Err(refused(
                    "StandingsForApps.NoSuchTournament",
                    "There is no such tournament.",
                ));
            }
            CompetitionOfApps::NoCompetition => {
                return Err(refused(
                    "StandingsForApps.NoSuchCompetition",
                    "There is no such competition.",
                ));
            }
            CompetitionOfApps::Competition { head, .. } => head,
        };
        let block = match head.kind.as_str() {
            "block" => true,
            "swiss" => false,
            _ => {
                return Err(refused(
                    "StandingsForApps.NoStandings",
                    "A knockout and a test have no standings.",
                ));
            }
        };
        let kept = self.standings.standings_kept(&head.id).await?;
        // Who each line is, by the tournament's player the competition entered. Players set
        // aside are among them, as a line of one is still told.
        let known = self.pages.names_of_players(&query.tournament).await?;
        // The rows of a block's grid are read from the same list its page lists them from, rather
        // than from a narrower query of their own, so that the two are worked out alike. Like the
        // names, it is a read apart from the standings', so a player entered or moved between the
        // two reads is told as one of them saw it, until the app reads again.
        let rows: HashMap<String, i64> = if block {
            self.pages
                .players_of(&head.id)
                .await?
                .into_iter()
                .zip(1..)
                .map(|(player, row)| (player.entry_id, row))
                .collect()
        } else {
            HashMap::new()
        };
        // A line of a player the tournament does not have is left out, as it is where the read
        // models are not whole, rather than told as nobody.
        let standings = kept
            .standings
            .into_iter()
            .filter_map(|line| {
                let name = known.get(&line.tournament_player_id)?.clone();
                Some(StandingForApps {
                    player_id: line.tournament_player_id,
                    name,
                    withdrawn: line.withdrawn,
                    played: line.played,
                    won: line.won,
                    lost: line.lost,
                    games_won: if block { line.games_won } else { None },
                    net_games: if block { line.net_games } else { None },
                    net_hoops: line.net_hoops,
                    position: line.place,
                    shared: line.shared,
                    // A line the page does not list has no row to say, and is told without one
                    // rather than given an invented one; both come from the same entries, so it
                    // does not happen in practice.
                    display_order: rows.get(&line.entry_id).copied(),
                })
            })
            .collect();
        Ok(StandingsToTell {
            competition: head,
            standings,
        })
    }
}
