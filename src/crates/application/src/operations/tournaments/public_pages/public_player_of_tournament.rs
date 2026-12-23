//! A player of a tournament, as their page shows them to anybody: their games in use, the most
//! recently added first, and the competitions they play in.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GamesKept,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::{
    CompetitionOfTournament, TournamentCommentaries,
};
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, heading_of, player_page_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    CompetitionInUse, PeopleOfTournament, PlayerOfTournamentPage, TeamOfTournamentPage,
    TournamentPages,
};

/// The player found by `slug` in the tournament of the website being read found at `address`,
/// now or before, as their page shows them. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicPlayerOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The player's slug, as "sam-someone".
    pub slug: String,
}

/// Another player, as a player's page names them and leads to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opponent {
    /// What the tournament calls them now.
    pub name: String,
    /// Where their page is found, as "2026/ac/spring-open/players/alex-another".
    pub address: String,
    /// The short name of the team they play for, as "ENG", or nothing for a tournament's own
    /// player, who plays for no team.
    pub team: Option<String>,
}

/// How a game went for the player it is said of: the player whose page it is on, or the player
/// of a Swiss whose result it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameResult {
    /// They beat their opponent.
    Won,
    /// They lost to their opponent.
    Lost,
    /// Nobody won.
    Drawn,
}

/// One of a player's games, as they played it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfPlayer {
    /// Whether the player beat their opponent, lost to them, or drew with them.
    pub result: GameResult,
    /// Who they played.
    pub opponent: Opponent,
    /// The player's score, as it was typed.
    pub score: String,
    /// Their opponent's, as it was typed.
    pub opponent_score: String,
    /// Whether it was played but counts for nothing: withdrawn itself, or played in a competition
    /// the player or their opponent has withdrawn from.
    pub withdrawn: bool,
    /// The competition it was played in.
    pub competition: CompetitionOfTournament,
    /// When it was added.
    pub added_at: ReadOnlyDate,
}

/// A player as their page shows them, and the tournament it is a section of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, whose players are its teams'.
    pub played_by_teams: bool,
    /// What the tournament calls the player now.
    pub name: String,
    /// Every game of theirs in use, the most recently added first.
    pub games: Vec<GameOfPlayer>,
    /// Every competition in use they are entered in, or for a team's player, every test in use
    /// their team plays in, in reverse of the tournament's order.
    pub entered: Vec<CompetitionOfTournament>,
}

impl Query for PublicPlayerOfTournament {
    type Answer = PlayerToRead;
}

/// What a player's page is read by: the read models alone, the tournament, its players and its
/// competitions, and each competition's games, so that it asks the events nothing.
pub struct PublicPlayerOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicPlayerOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicPlayerOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicPlayerOfTournamentHandler {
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

/// A slug no player of the tournament has, an archived player's, or that of a player of an
/// archived team, is refused as `PublicPlayerOfTournament.NoSuchPlayer`, since none is a player a
/// reader is sent to; an address no tournament of the website has been found at, or an archived
/// tournament's, as `PublicPlayerOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicPlayerOfTournamentHandler {
    type Query = PublicPlayerOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where the team the player was found in does not have them, which it always does, since that
    /// is how it was found.
    async fn handle(&self, query: &PublicPlayerOfTournament) -> Result<PlayerToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicPlayerOfTournament.NoSuchTournament",
        )
        .await?;
        let address = &tournament.address;
        let people = self.pages.people_of(&tournament.id).await?;
        let wanted = Some(query.slug.as_str());
        // The player, whether the tournament's own or one of a team's, and the team they play for
        // where they are a team's.
        let own = people
            .players
            .iter()
            .find(|player| !player.archived && player.slug.as_deref() == wanted);
        let team = people.teams.iter().find(|team| {
            !team.archived
                && team
                    .players
                    .iter()
                    .any(|player| !player.archived && player.slug.as_deref() == wanted)
        });
        let (player_id, name) = id_and_name_of(own, team, wanted)?;
        let opponents = opponents_by_id(&people, address);
        let nobody = Opponent {
            name: String::new(),
            address: address.clone(),
            team: None,
        };
        let mut games: Vec<GameOfPlayer> = Vec::new();
        let mut entered: Vec<CompetitionOfTournament> = Vec::new();
        for shape in self.pages.competitions_in_use(&tournament.id).await? {
            let test = shape.kind == "test";
            if !plays_in(&shape, own.is_some(), team) {
                continue;
            }
            let Some(competition) = tournament
                .competitions
                .iter()
                .find(|each| each.id == shape.id)
            else {
                continue;
            };
            let kept = self.games.games_kept(&shape.id).await?;
            // Each player in the competition by the id its games name them by.
            let named: HashMap<&str, &str> = if test {
                HashMap::new()
            } else {
                kept.entries
                    .iter()
                    .map(|entry| (entry.id.as_str(), entry.tournament_player_id.as_str()))
                    .collect()
            };
            let theirs = if test {
                player_id.as_str()
            } else {
                let Some(entry) = kept
                    .entries
                    .iter()
                    .find(|entry| entry.tournament_player_id == player_id)
                else {
                    continue;
                };
                entry.id.as_str()
            };
            let opponent_of = |written: &str| -> Opponent {
                let player = if test {
                    Some(written)
                } else {
                    named.get(written).copied()
                };
                player
                    .and_then(|player| opponents.get(player))
                    .cloned()
                    .unwrap_or_else(|| nobody.clone())
            };
            entered.push(competition.clone());
            games.extend(games_played_in(
                &kept,
                &shape.kind,
                theirs,
                &opponent_of,
                competition,
            ));
        }
        // The most recently added first, and of games added at the same moment, the one listed
        // later first, so that the list reads back from now.
        games.reverse();
        games.sort_by_key(|game| std::cmp::Reverse(game.added_at.to_millis()));
        entered.reverse();
        Ok(PlayerToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            name,
            games,
            entered,
        })
    }
}

fn id_and_name_of(
    own: Option<&PlayerOfTournamentPage>,
    team: Option<&TeamOfTournamentPage>,
    wanted: Option<&str>,
) -> Result<(String, String), Failure> {
    match (own, team) {
        (Some(player), _) => Ok((player.player_id.clone(), player.name.clone())),
        (None, Some(team)) => Ok(team
            .players
            .iter()
            .find(|player| !player.archived && player.slug.as_deref() == wanted)
            .map(|player| (player.player_id.clone(), player.name.clone()))
            .expect("the team was found by the player")),
        (None, None) => Err(Box::new(Refused::new(
            "PublicPlayerOfTournament.NoSuchPlayer",
            "The tournament has no such player.",
        ))),
    }
}

// Every player by their id, as an opponent is named and found: the tournament's own, and every
// team's, since a game in a test names its players by their own ids.
fn opponents_by_id<'a>(
    people: &'a PeopleOfTournament,
    address: &str,
) -> HashMap<&'a str, Opponent> {
    let mut opponents: HashMap<&str, Opponent> = HashMap::new();
    for player in &people.players {
        opponents.insert(
            &player.player_id,
            Opponent {
                name: player.name.clone(),
                address: player_page_of(address, player.slug.as_deref()),
                team: None,
            },
        );
    }
    for each in &people.teams {
        for player in &each.players {
            opponents.insert(
                &player.player_id,
                Opponent {
                    name: player.name.clone(),
                    address: player_page_of(address, player.slug.as_deref()),
                    team: Some(each.short_name.clone()),
                },
            );
        }
    }
    opponents
}

// A team's players are not entered in a test one by one but play in it for their team, and its
// games name them by their own ids; anybody else is entered in a competition, and its games name
// its entries.
fn plays_in(
    shape: &CompetitionInUse,
    own_found: bool,
    team: Option<&TeamOfTournamentPage>,
) -> bool {
    if shape.kind == "test" {
        team.is_some_and(|team| {
            shape.first_team.as_deref() == Some(team.id.as_str())
                || shape.second_team.as_deref() == Some(team.id.as_str())
        })
    } else {
        own_found
    }
}

fn games_played_in(
    kept: &GamesKept,
    kind: &str,
    theirs: &str,
    opponent_of: &impl Fn(&str) -> Opponent,
    competition: &CompetitionOfTournament,
) -> Vec<GameOfPlayer> {
    let mut played = Vec::new();
    // Only in a block or a Swiss does a player's withdrawing take their games with it: in a
    // knockout each decided a match that stands.
    let withdrawn: HashSet<&str> = if kind == "block" || kind == "swiss" {
        kept.entries
            .iter()
            .filter(|entry| entry.withdrawn)
            .map(|entry| entry.id.as_str())
            .collect()
    } else {
        HashSet::new()
    };
    for game in &kept.games {
        // Listed by when it was added, which a game kept before that was said has not got, so by
        // when it last changed until the read models are made again.
        let added_at = game.added_at.unwrap_or(game.changed_at);
        let won = game.winner == theirs;
        if game.archived || (!won && game.loser != theirs) {
            continue;
        }
        let (score, opponent_score, opponent) = if won {
            (&game.winner_score, &game.loser_score, &game.loser)
        } else {
            (&game.loser_score, &game.winner_score, &game.winner)
        };
        played.push(GameOfPlayer {
            result: if game.drawn {
                GameResult::Drawn
            } else if won {
                GameResult::Won
            } else {
                GameResult::Lost
            },
            opponent: opponent_of(opponent),
            score: score.clone(),
            opponent_score: opponent_score.clone(),
            withdrawn: game.withdrawn
                || withdrawn.contains(game.winner.as_str())
                || withdrawn.contains(game.loser.as_str()),
            competition: competition.clone(),
            added_at,
        });
    }
    played
}
