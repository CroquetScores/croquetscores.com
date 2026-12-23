//! A block of a tournament, as its pages show it to anybody: its players in its order and ranked,
//! with their totals and places, and its games.

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    Carried, CompetitionGames, EntryKept,
};
use crate::operations::tournaments::its_competitions::placings_of_block::{
    Placing, TellsApartBy, tells_apart_by_of,
};
use crate::operations::tournaments::its_competitions::standings_of_block::{
    StandingsOfBlock, stand_block,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    CompetitionRefusals, TournamentHeading, competition_of_page, heading_of, player_page_of,
    tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    PlayerOfPage, TournamentPages,
};

/// The block found by `slug` in the tournament of the website being read found at `address`, now
/// or before, as its pages show it. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicBlockOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The block's slug, as "block-a".
    pub slug: String,
}

/// What the block is played as, and what its players are told apart by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockOfPage {
    /// What it is called.
    pub name: String,
    /// How many games each match between two of its players is the best of.
    pub best_of: u32,
    /// How many matches of it two of its players play.
    pub rounds: u32,
    /// The most hoops a game in it is played to, or nothing where it has no most.
    pub maximum_hoops: Option<u32>,
    /// Whether it is played as Advantage Golf Croquet, whose scores are percentages.
    pub advantage: bool,
    /// How its players level on matches won are told apart, by code.
    pub tie_break: String,
    /// Whether any two players who have not withdrawn are level on the share of their decided
    /// matches they have won, which is when a page says how they are told apart.
    pub level_on_matches_won: bool,
    /// What tells those players apart, in the order it is looked at.
    pub tells_apart_by: Vec<TellsApartBy>,
}

/// A player entered in a block, as its grid shows them, and their totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfBlock {
    /// What the block's games name them by.
    pub id: String,
    /// What the tournament keeps them by.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// What they represent, if anything.
    pub representing: Option<String>,
    /// Their handicap, if they have one.
    pub handicap: Option<String>,
    /// The flag they fly, if any.
    pub flag: Option<String>,
    /// Where their page is found.
    pub address: String,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
    /// The matches they have won, with the match wins they carry forward.
    pub matches_won: i64,
    /// The matches they have lost, with the match losses they carry forward.
    pub matches_lost: i64,
    /// The games they have won, with the game wins they carry forward.
    pub games_won: i64,
    /// The games they have won less those they have lost, with what they carry forward of each.
    pub net_games: i64,
    /// The points they have scored less those scored against them, with the hoops for and
    /// against they carry forward.
    pub net_hoops: i64,
    /// Their place, or nothing where they have none.
    pub placing: Option<Placing>,
    /// What they carry forward, each count as it was given and nothing where it was not, a
    /// withdrawn player's as well though it counts for nothing, since the grid shows it apart from
    /// the totals it is counted in and strikes a withdrawn player's through.
    pub carried: Carried,
}

/// One of a block's games, its scores as they were typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfBlock {
    /// What the game is kept by.
    pub id: String,
    /// The id of the player who won it, as a player of the block has it.
    pub winner: String,
    /// The winner's score.
    pub winner_score: String,
    /// The id of the player who lost it.
    pub loser: String,
    /// The loser's score.
    pub loser_score: String,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing.
    pub withdrawn: bool,
    /// When it was added.
    pub added_at: ReadOnlyDate,
}

/// A block as its pages show it, and the tournament it is a section of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// The block.
    pub block: BlockOfPage,
    /// The most hoops a game of the tournament's sport is played to unless a block says
    /// otherwise, so that the page can say only what is unusual.
    pub usual_maximum_hoops: u32,
    /// Every player entered in it, withdrawn or not, in the block's order.
    pub players: Vec<PlayerOfBlock>,
    /// Every game of it in use, withdrawn ones among them, in the order they were added.
    pub games: Vec<GameOfBlock>,
    /// The ids of its players ranked, those who have withdrawn last once anything has been
    /// played: before then, every player in the block's order.
    pub ranked: Vec<String>,
}

impl Query for PublicBlockOfTournament {
    type Answer = BlockToRead;
}

/// What a block's pages are read by: the read models alone, the tournament and the block's rules,
/// and its games and players, so that it asks the events nothing.
pub struct PublicBlockOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicBlockOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicBlockOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicBlockOfTournamentHandler {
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

/// A knockout, a Swiss or a test is refused as `PublicBlockOfTournament.NotABlock`; a slug no
/// competition of the tournament has, or an archived competition's, as
/// `PublicBlockOfTournament.NoSuchCompetition`; and an address no tournament of the website has
/// been found at, or an archived tournament's, as `PublicBlockOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicBlockOfTournamentHandler {
    type Query = PublicBlockOfTournament;

    async fn handle(&self, query: &PublicBlockOfTournament) -> Result<BlockToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicBlockOfTournament.NoSuchTournament",
        )
        .await?;
        let block = competition_of_page(
            self.pages.as_ref(),
            &tournament,
            &query.slug,
            "block",
            CompetitionRefusals {
                no_such_competition: "PublicBlockOfTournament.NoSuchCompetition",
                not_of_kind: "PublicBlockOfTournament.NotABlock",
                sentence: "The competition is not a block.",
            },
        )
        .await?;
        let kept = self.games.games_kept(&block.id).await?;
        let usual = Sport::from_str(&tournament.sport)
            .map_err(as_refusal)?
            .usual_maximum_hoops();
        let best_of = block.best_of.unwrap_or(1);
        // A block whose rules are not kept yet is played as an ordinary one.
        let tie_break = match &block.tie_break {
            Some(code) => TieBreak::from_str(code).map_err(as_refusal)?,
            None => TieBreak::UNLESS_TOLD,
        };
        // Standings are worked out by what each match is the best of and by the tie break, so a
        // block that has not had them kept has none: its players are answered as having played
        // nothing, with no place, and none is ranked.
        let standings = if block.best_of.is_some() && block.tie_break.is_some() {
            stand_block(
                &kept.entries,
                &kept.games,
                best_of,
                tie_break,
                block.advantage,
            )?
        } else {
            StandingsOfBlock::default()
        };
        let withdrawn: HashSet<&str> = kept
            .entries
            .iter()
            .filter(|entry| entry.withdrawn)
            .map(|entry| entry.id.as_str())
            .collect();
        let players = players_of_block(
            self.pages.players_of(&block.id).await?,
            &standings,
            &kept.entries,
            &tournament.address,
        );
        let shown: HashSet<&str> = players.iter().map(|player| player.id.as_str()).collect();
        let ranked = standings
            .ranked
            .iter()
            .map(|standing| standing.entry_id.clone())
            .filter(|id| shown.contains(id.as_str()))
            .collect();
        // What counts for nothing is still shown, and answered as withdrawn, so that the pages
        // strike it through. Archived games are not shown.
        let games = kept
            .games
            .iter()
            .filter(|game| !game.archived)
            .map(|game| GameOfBlock {
                id: game.id.clone(),
                winner: game.winner.clone(),
                winner_score: game.winner_score.clone(),
                loser: game.loser.clone(),
                loser_score: game.loser_score.clone(),
                drawn: game.drawn,
                withdrawn: game.withdrawn
                    || withdrawn.contains(game.winner.as_str())
                    || withdrawn.contains(game.loser.as_str()),
                added_at: game.added_at.unwrap_or(game.changed_at),
            })
            .collect();
        Ok(BlockToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            block: BlockOfPage {
                name: block.name,
                best_of,
                rounds: block.rounds.unwrap_or(1),
                maximum_hoops: match block.maximum_hoops {
                    Some(said) => said,
                    None => Some(usual),
                },
                advantage: block.advantage,
                tie_break: tie_break.code().to_owned(),
                level_on_matches_won: standings.level_on_matches_won,
                tells_apart_by: tells_apart_by_of(tie_break, best_of),
            },
            usual_maximum_hoops: usual,
            players,
            games,
            ranked,
        })
    }
}

fn players_of_block(
    players: Vec<PlayerOfPage>,
    standings: &StandingsOfBlock,
    entries: &[EntryKept],
    tournament_address: &str,
) -> Vec<PlayerOfBlock> {
    players
        .into_iter()
        .map(|player| {
            // A player with no standing is one the games have not been kept for yet, which is as
            // having played nothing.
            let standing = standings
                .ranked
                .iter()
                .find(|standing| standing.entry_id == player.entry_id);
            PlayerOfBlock {
                address: player_page_of(tournament_address, Some(&player.slug)),
                matches_won: standing.map_or(0, |standing| standing.matches_won),
                matches_lost: standing.map_or(0, |standing| standing.matches_lost),
                games_won: standing.map_or(0, |standing| standing.games_won),
                net_games: standing.map_or(0, |standing| standing.net_games),
                net_hoops: standing.map_or(0, |standing| standing.net_hoops),
                placing: standing.and_then(|standing| standing.placing),
                // Only beside the totals it is counted in: where there is no standing the totals
                // are answered as 0, and a carry forward beside them would say that less than
                // nothing was played.
                carried: standing
                    .and_then(|_| entries.iter().find(|entry| entry.id == player.entry_id))
                    .map_or_else(Carried::default, |entry| entry.carried),
                id: player.entry_id,
                player_id: player.player_id,
                name: player.name,
                representing: player.representing,
                handicap: player.handicap,
                flag: player.flag,
                withdrawn: player.withdrawn,
            }
        })
        .collect()
}
