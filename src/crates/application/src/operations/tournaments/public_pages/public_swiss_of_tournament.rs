//! A Swiss of a tournament, as its pages show it to anybody: its players in its order and ranked,
//! with their totals and results, and its games.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::sport::Sport;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GameKept,
};
use crate::operations::tournaments::its_competitions::games_that_count::points_of;
use crate::operations::tournaments::its_competitions::standings_of_swiss::stand_swiss;
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::public_player_of_tournament::GameResult;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    CompetitionRefusals, TournamentHeading, competition_of_page, heading_of, player_page_of,
    tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    PlayerOfPage, TournamentPages,
};

/// The Swiss found by `slug` in the tournament of the website being read found at `address`, now
/// or before, as its pages show it. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicSwissOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The Swiss's slug, as "zed".
    pub slug: String,
}

/// A player as a game of a competition names them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerInGame {
    /// What the tournament keeps them by, or nothing where no player of the tournament is found
    /// for them.
    pub player_id: String,
    /// What the tournament calls them now, or nothing, the same way.
    pub name: String,
    /// What they represent, if anything.
    pub representing: Option<String>,
    /// Their handicap, if they have one.
    pub handicap: Option<String>,
    /// The flag they fly, if any.
    pub flag: Option<String>,
    /// Where their page is found: the tournament's, where no player is found for them.
    pub address: String,
}

/// One game a player of a Swiss played, as their row of its grid shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultOfSwiss {
    /// Who they played, by name.
    pub opponent_name: String,
    /// Where their opponent's page is found.
    pub opponent_address: String,
    /// How it went for them.
    pub outcome: GameResult,
    /// Their points less their opponent's.
    pub margin: i64,
    /// What follows the points of each score, as "tp", the winner's first.
    pub peeling: String,
    /// Whether it was played but counts for nothing.
    pub withdrawn: bool,
}

/// A player entered in a Swiss, with their totals and their results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfSwiss {
    /// What the Swiss's games name them by.
    pub id: String,
    /// Who they are, as the tournament's pages show them.
    pub player: PlayerInGame,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
    /// The games they have played, with the game wins and losses they carry forward.
    pub games_played: i64,
    /// The games they have won, with the game wins they carry forward.
    pub games_won: i64,
    /// The points they have scored less those scored against them, with the hoops for and
    /// against they carry forward.
    pub net_hoops: i64,
    /// Each game they played, in the order the games were added.
    pub results: Vec<ResultOfSwiss>,
}

/// One of a Swiss's games, its scores as they were typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfSwiss {
    /// What the game is kept by.
    pub id: String,
    /// Who won it.
    pub winner: PlayerInGame,
    /// The winner's score.
    pub winner_score: String,
    /// Who lost it.
    pub loser: PlayerInGame,
    /// The loser's score.
    pub loser_score: String,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing.
    pub withdrawn: bool,
    /// When it was added.
    pub added_at: ReadOnlyDate,
}

/// What the Swiss is played as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwissOfPage {
    /// What it is called.
    pub name: String,
    /// The most hoops a game in it is played to, or nothing where it has no most.
    pub maximum_hoops: Option<u32>,
    /// Whether it is played as Advantage Golf Croquet.
    pub advantage: bool,
}

/// A Swiss as its pages show it, and the tournament it is a section of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwissToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// The Swiss.
    pub swiss: SwissOfPage,
    /// The most hoops a game of the tournament's sport is played to unless a Swiss says
    /// otherwise, so that the page can say only what is unusual.
    pub usual_maximum_hoops: u32,
    /// Every player entered in it, withdrawn or not, in the Swiss's order.
    pub players: Vec<PlayerOfSwiss>,
    /// The ids of its players ranked.
    pub ranked: Vec<String>,
    /// Every game of it in use, withdrawn ones among them, in the order they were added.
    pub games: Vec<GameOfSwiss>,
}

impl Query for PublicSwissOfTournament {
    type Answer = SwissToRead;
}

/// What a Swiss's pages are read by: the read models alone.
pub struct PublicSwissOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicSwissOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicSwissOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicSwissOfTournamentHandler {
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

// What follows the points of a score as the scorer wrote it, as "tp" in "26tp". Taken from the
// writing rather than asked of the score, so that the rankings text file, which reads it the
// same way, and this page agree.
fn peeling_of(written: &str) -> &str {
    written
        .trim_start()
        .trim_start_matches(|each: char| each.is_ascii_digit())
        .trim()
}

/// A block, a knockout or a test is refused as `PublicSwissOfTournament.NotASwiss`; a slug no
/// competition of the tournament has, or an archived competition's, as
/// `PublicSwissOfTournament.NoSuchCompetition`; and an address no tournament of the website has
/// been found at, or an archived tournament's, as `PublicSwissOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicSwissOfTournamentHandler {
    type Query = PublicSwissOfTournament;

    async fn handle(&self, query: &PublicSwissOfTournament) -> Result<SwissToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicSwissOfTournament.NoSuchTournament",
        )
        .await?;
        let swiss = competition_of_page(
            self.pages.as_ref(),
            &tournament,
            &query.slug,
            "swiss",
            CompetitionRefusals {
                no_such_competition: "PublicSwissOfTournament.NoSuchCompetition",
                not_of_kind: "PublicSwissOfTournament.NotASwiss",
                sentence: "The competition is not a Swiss.",
            },
        )
        .await?;
        let kept = self.games.games_kept(&swiss.id).await?;
        let usual = Sport::from_str(&tournament.sport)
            .map_err(as_refusal)?
            .usual_maximum_hoops();
        // Worked out of the games as the page is read, as a block's are: the working out is the
        // same one the kept standings are made by (`competition_standings.rs`), so the two say
        // the same.
        let standings = stand_swiss(&kept.entries, &kept.games, swiss.advantage)?;
        let in_use: Vec<&GameKept> = kept.games.iter().filter(|game| !game.archived).collect();
        let withdrawn: HashSet<&str> = kept
            .entries
            .iter()
            .filter(|entry| entry.withdrawn)
            .map(|entry| entry.id.as_str())
            .collect();
        // What counts for nothing is still among the results and the games, and said to be
        // withdrawn, so that the pages strike it through.
        let counts_for_nothing = |game: &GameKept| {
            game.withdrawn
                || withdrawn.contains(game.winner.as_str())
                || withdrawn.contains(game.loser.as_str())
        };
        let entered = self.pages.players_of(&swiss.id).await?;
        let named = players_named(&entered, &tournament.address);
        // Who a game names where no player of the Swiss is found for them: nobody, whose page is
        // the tournament's.
        let nameless = PlayerInGame {
            address: tournament.address.clone(),
            ..PlayerInGame::default()
        };
        let named_or_nobody = |id: &str| named.get(id).cloned().unwrap_or_else(|| nameless.clone());
        let mut players = Vec::with_capacity(entered.len());
        for each in &entered {
            let results = results_of_player(
                &each.entry_id,
                &in_use,
                &named_or_nobody,
                &counts_for_nothing,
            )?;
            // A player with no standing is one the games have not been kept for yet, which is as
            // having played nothing.
            let standing = standings
                .iter()
                .find(|standing| standing.entry_id == each.entry_id);
            players.push(PlayerOfSwiss {
                id: each.entry_id.clone(),
                player: named_or_nobody(&each.entry_id),
                withdrawn: each.withdrawn,
                games_played: standing.map_or(0, |standing| standing.games_played),
                games_won: standing.map_or(0, |standing| standing.games_won),
                net_hoops: standing.map_or(0, |standing| standing.net_hoops),
                results,
            });
        }
        Ok(SwissToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            swiss: SwissOfPage {
                name: swiss.name,
                maximum_hoops: swiss.maximum_hoops.unwrap_or(Some(usual)),
                advantage: swiss.advantage,
            },
            usual_maximum_hoops: usual,
            ranked: standings
                .iter()
                .map(|standing| standing.entry_id.clone())
                .filter(|id| named.contains_key(id.as_str()))
                .collect(),
            games: in_use
                .iter()
                .map(|game| GameOfSwiss {
                    id: game.id.clone(),
                    winner: named_or_nobody(&game.winner),
                    winner_score: game.winner_score.clone(),
                    loser: named_or_nobody(&game.loser),
                    loser_score: game.loser_score.clone(),
                    drawn: game.drawn,
                    withdrawn: counts_for_nothing(game),
                    added_at: game.added_at.unwrap_or(game.changed_at),
                })
                .collect(),
            players,
        })
    }
}

fn players_named<'a>(
    entered: &'a [PlayerOfPage],
    tournament_address: &str,
) -> HashMap<&'a str, PlayerInGame> {
    entered
        .iter()
        .map(|player| {
            (
                player.entry_id.as_str(),
                PlayerInGame {
                    player_id: player.player_id.clone(),
                    name: player.name.clone(),
                    representing: player.representing.clone(),
                    handicap: player.handicap.clone(),
                    flag: player.flag.clone(),
                    address: player_page_of(tournament_address, Some(&player.slug)),
                },
            )
        })
        .collect()
}

fn results_of_player(
    entry_id: &str,
    in_use: &[&GameKept],
    named_or_nobody: &impl Fn(&str) -> PlayerInGame,
    counts_for_nothing: &impl Fn(&GameKept) -> bool,
) -> Result<Vec<ResultOfSwiss>, Failure> {
    let mut results = Vec::new();
    for game in in_use {
        let won = game.winner == entry_id;
        if !won && game.loser != entry_id {
            continue;
        }
        let (theirs, against, opponent) = if won {
            (&game.winner_score, &game.loser_score, &game.loser)
        } else {
            (&game.loser_score, &game.winner_score, &game.winner)
        };
        let opponent = named_or_nobody(opponent);
        results.push(ResultOfSwiss {
            opponent_name: opponent.name,
            opponent_address: opponent.address,
            outcome: if game.drawn {
                GameResult::Drawn
            } else if won {
                GameResult::Won
            } else {
                GameResult::Lost
            },
            margin: points_of(theirs)? - points_of(against)?,
            peeling: format!(
                "{}{}",
                peeling_of(&game.winner_score),
                peeling_of(&game.loser_score)
            ),
            withdrawn: counts_for_nothing(game),
        });
    }
    Ok(results)
}
