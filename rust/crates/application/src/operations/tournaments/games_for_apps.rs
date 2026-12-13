//! The games of a competition, for apps (`games_for_apps.feature`): who the competition is, and
//! every game of it in use, a knockout's each with its round, and a test's under the match each is
//! in.
//!
//! Asked of the read models alone, and not of the events. The TypeScript site's read model of a
//! competition's games keeps who each game names besides; this one does not, so who they are, and
//! a test's first team, are read of what the tournament's pages read, which keeps every player,
//! archived ones among them, as a game names whoever played it.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::competition_games::{CompetitionGames, GamesKept};
use crate::operations::tournaments::games_to_tell::{
    GameToTell, SideOfGameToTell, WhoPlayed, games_to_tell,
};
use crate::operations::tournaments::knockout_play_of_kept::matches_of_kept;
use crate::operations::tournaments::tournament_contents::{
    CompetitionHead, CompetitionOfApps, TournamentContents,
};
use crate::operations::tournaments::tournament_pages::TournamentPages;
use crate::query::Query;
use crate::query_handler::QueryHandler;

/// The games of the competition `competition` of the tournament `tournament`, both by their ids as
/// they are written, of the website being read. For anybody, so it names nobody.
#[derive(Debug)]
pub struct GamesForApps {
    /// The host of the website being read.
    pub website: String,
    /// The tournament's id.
    pub tournament: String,
    /// The competition's id.
    pub competition: String,
}

/// One game of a competition, as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameForApps {
    /// Its id, as it is written.
    pub id: String,
    /// Where the game was drawn, which of the two is called the winner is only the order they
    /// were typed.
    pub winner: SideOfGameToTell,
    /// The other of the two.
    pub loser: SideOfGameToTell,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing.
    pub withdrawn: bool,
    /// The round of a knockout it was played in, the first being 1, and nothing in any other
    /// competition.
    pub round: Option<u32>,
    /// When it was last changed: added, corrected, moved, withdrawn, archived or restored.
    pub changed_at: ReadOnlyDate,
}

/// A match of a test between two players, one of each team, and the games of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchForApps {
    /// The player of the test's first team, then the player of its second.
    pub players: [WhoPlayed; 2],
    /// Its games, in the order they were added.
    pub games: Vec<GameForApps>,
}

/// The games of a competition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GamesOfCompetition {
    /// Every game of a block, a Swiss or a knockout, in the order they were added.
    Games(Vec<GameForApps>),
    /// A test's matches, in the order the first game of each was added.
    Matches(Vec<MatchForApps>),
}

/// Who the competition is, and its games.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamesToTell {
    /// Who the competition is.
    pub competition: CompetitionHead,
    /// Its games.
    pub games: GamesOfCompetition,
}

impl Query for GamesForApps {
    type Answer = GamesToTell;
}

/// Answers `GamesForApps`. An id that is none is refused as one there is not, since an app that
/// mistyped an address has no use for a finer answer, and so is an archived tournament or
/// competition, and a competition of another tournament.
pub struct GamesForAppsHandler {
    contents: Arc<dyn TournamentContents>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
}

impl std::fmt::Debug for GamesForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GamesForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl GamesForAppsHandler {
    /// Reads the competition of `contents`, who played of `pages`, and its games of `games`.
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

    // Whoever a game of the competition can name, by the id it names them by: a player of the
    // competition by the id it gives them, and a player of a team by their own, in a test. With
    // each the team they are of, which a test's matches are sided by. Every team's players are
    // mapped, where the TypeScript maps only the test's two teams': a game names only players of
    // its own teams, so the others are never looked up, and leaving them in saves a filter.
    async fn who_played(
        &self,
        tournament: &str,
        kept: &GamesKept,
    ) -> Result<HashMap<String, (WhoPlayed, Option<String>)>, Failure> {
        let people = self.pages.people_of(tournament).await?;
        let mut who = HashMap::new();
        for entry in &kept.entries {
            if let Some(player) = people
                .players
                .iter()
                .find(|player| player.player_id == entry.tournament_player_id)
            {
                let played = WhoPlayed {
                    player_id: player.player_id.clone(),
                    name: player.name.clone(),
                };
                who.insert(entry.id.clone(), (played, None));
            }
        }
        for team in &people.teams {
            for player in &team.players {
                let played = WhoPlayed {
                    player_id: player.player_id.clone(),
                    name: player.name.clone(),
                };
                who.insert(player.player_id.clone(), (played, Some(team.id.clone())));
            }
        }
        Ok(who)
    }
}

// The round each game that counts was played in, the first being 1, as a knockout's draw says it.
fn rounds_of(kept: &GamesKept) -> Result<HashMap<String, u32>, Failure> {
    let mut rounds = HashMap::new();
    for played in matches_of_kept(kept)? {
        let round = u32::try_from(played.round + 1).map_err(|failure| failure.to_string())?;
        for game in &played.games {
            rounds.insert(game.id().value().to_owned(), round);
        }
    }
    Ok(rounds)
}

fn for_apps(game: GameToTell, rounds: &HashMap<String, u32>) -> GameForApps {
    GameForApps {
        round: rounds.get(&game.id).copied(),
        id: game.id,
        winner: game.winner,
        loser: game.loser,
        drawn: game.drawn,
        withdrawn: game.withdrawn,
        changed_at: game.changed_at,
    }
}

// The matches of a test, in the order the first game of each was added, each between the two
// players who play it, the first team's on the first side.
fn matches_of(
    games: Vec<GameForApps>,
    teams: &HashMap<String, Option<String>>,
    first_team: Option<&str>,
) -> Vec<MatchForApps> {
    let mut matches: Vec<MatchForApps> = Vec::new();
    for game in games {
        let one = WhoPlayed {
            player_id: game.winner.player_id.clone(),
            name: game.winner.name.clone(),
        };
        let other = WhoPlayed {
            player_id: game.loser.player_id.clone(),
            name: game.loser.name.clone(),
        };
        let of_first = teams.get(&one.player_id).cloned().flatten().as_deref() == first_team;
        let players = if of_first { [one, other] } else { [other, one] };
        let between = |each: &&mut MatchForApps| {
            each.players[0].player_id == players[0].player_id
                && each.players[1].player_id == players[1].player_id
        };
        if let Some(found) = matches.iter_mut().find(between) {
            found.games.push(game);
        } else {
            matches.push(MatchForApps {
                players,
                games: vec![game],
            });
        }
    }
    matches
}

#[async_trait]
impl QueryHandler for GamesForAppsHandler {
    type Query = GamesForApps;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `CompetitionPlayerId::bye`, `TournamentPlayerId::bye` or
    /// `matches_of_kept` does, and each says why it does not.
    async fn handle(&self, query: &GamesForApps) -> Result<GamesToTell, Failure> {
        let head = match self
            .contents
            .competition(&query.website, &query.tournament, &query.competition)
            .await?
        {
            CompetitionOfApps::NoTournament => {
                return Err(as_refusal("GamesForApps.NoSuchTournament").into());
            }
            CompetitionOfApps::NoCompetition => {
                return Err(as_refusal("GamesForApps.NoSuchCompetition").into());
            }
            CompetitionOfApps::Competition { head, .. } => head,
        };
        let kept = self.games.games_kept(&head.id).await?;
        let known = self.who_played(&query.tournament, &kept).await?;
        let who: HashMap<String, WhoPlayed> = known
            .iter()
            .map(|(id, (played, _))| (id.clone(), played.clone()))
            .collect();
        let rounds = if head.kind == "knockout" {
            rounds_of(&kept)?
        } else {
            HashMap::new()
        };
        let games: Vec<GameForApps> = games_to_tell(&head.kind, &kept, &who)?
            .into_iter()
            .map(|game| for_apps(game, &rounds))
            .collect();
        if head.kind != "test" {
            return Ok(GamesToTell {
                competition: head,
                games: GamesOfCompetition::Games(games),
            });
        }
        let first_team = self
            .pages
            .competitions_in_use(&query.tournament)
            .await?
            .into_iter()
            .find(|competition| competition.id == head.id)
            .and_then(|competition| competition.first_team);
        // Each player's team, by the id the tournament keeps them by, which a game told names them by.
        let teams: HashMap<String, Option<String>> = known
            .into_values()
            .map(|(played, team)| (played.player_id, team))
            .collect();
        Ok(GamesToTell {
            competition: head,
            games: GamesOfCompetition::Matches(matches_of(games, &teams, first_team.as_deref())),
        })
    }
}
