//! A knockout of a tournament, as its pages show it to anybody: its draw round by round, and its
//! games.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{CompetitionPlayer, Match, Side};
use croquetscores_domain::tournaments::value_objects::sport::Sport;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GamesKept,
};
use crate::operations::tournaments::its_competitions::knockout_play_of_kept::{
    matches_of_kept, players_of_kept,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::public_swiss_of_tournament::PlayerInGame;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    CompetitionRefusals, TournamentHeading, competition_of_page, heading_of, player_page_of,
    tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    PlayerOfPage, TournamentPages,
};

/// The knockout found by `slug` in the tournament of the website being read found at `address`,
/// now or before, as its pages show it. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicKnockoutOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
    /// The knockout's slug, as "finals".
    pub slug: String,
}

/// A player entered in a knockout, as its draw shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfKnockout {
    /// Who they are, as the tournament's pages show them.
    pub player: PlayerInGame,
    /// Whether they have withdrawn.
    pub withdrawn: bool,
}

/// One side of a match of a knockout's draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SideOfKnockout {
    /// A player.
    Player(PlayerOfKnockout),
    /// A bye: nobody, in a draw that is full.
    Bye,
    /// A place nobody has been entered in, or fed by one, in a draw that is not yet full.
    Empty,
    /// Somebody not yet known, where the match before it is not yet decided.
    NotYetKnown,
}

/// One of the games of a match, as the draw shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfMatch {
    /// Which side won it: 0 for the first, 1 for the second.
    pub winner: usize,
    /// The first side's score and the second's, as they were typed.
    pub scores: [String; 2],
}

/// One match of a knockout's draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchOfKnockout {
    /// Its two sides, in the order of the draw.
    pub sides: [SideOfKnockout; 2],
    /// Its games that count, oldest first.
    pub games: Vec<GameOfMatch>,
    /// Which side has won it, 0 or 1, or nothing where it is not yet decided or sends nobody
    /// through, as two byes drawn together do.
    pub winner: Option<usize>,
}

/// One round of a knockout's draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundOfKnockout {
    /// How many games each of its matches is the best of.
    pub best_of: u32,
    /// Its matches, in the order of the draw.
    pub matches: Vec<MatchOfKnockout>,
}

/// One of a knockout's games, its scores as they were typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfKnockout {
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
    /// Whether nobody won it, which a knockout's game never is, but said as every game's is.
    pub drawn: bool,
    /// When it was added.
    pub added_at: ReadOnlyDate,
    /// The round it was played in, the first being 1, or nothing where it is in no match of the
    /// draw.
    pub round: Option<usize>,
}

/// What the knockout is played as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnockoutOfPage {
    /// What it is called.
    pub name: String,
    /// The most hoops a game in it is played to, or nothing where it has no most.
    pub maximum_hoops: Option<u32>,
    /// Whether it is played as Advantage Golf Croquet.
    pub advantage: bool,
}

/// A knockout as its pages show it, and the tournament it is a section of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnockoutToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// The knockout.
    pub knockout: KnockoutOfPage,
    /// The most hoops a game of the tournament's sport is played to unless a knockout says
    /// otherwise, so that the page can say only what is unusual.
    pub usual_maximum_hoops: u32,
    /// Its rounds, first round first.
    pub rounds: Vec<RoundOfKnockout>,
    /// Every game of it in use, in the order they were added.
    pub games: Vec<GameOfKnockout>,
}

impl Query for PublicKnockoutOfTournament {
    type Answer = KnockoutToRead;
}

/// What a knockout's pages are read by: the read models alone. Its draw, its players and byes and
/// the games that count are kept, and its matches are played out of them by the same working out
/// the competition itself uses.
pub struct PublicKnockoutOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicKnockoutOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicKnockoutOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicKnockoutOfTournamentHandler {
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

// A side the draw's play has somebody or not yet anybody for, as the knockout's pages show it.
fn side_shown(side: &Side, shown: &HashMap<String, PlayerOfKnockout>) -> SideOfKnockout {
    match side {
        Side::Player(player) => shown
            .get(player.id().value())
            .map_or(SideOfKnockout::Empty, |player| {
                SideOfKnockout::Player(player.clone())
            }),
        Side::NotYetKnown => SideOfKnockout::NotYetKnown,
        Side::Nobody => SideOfKnockout::Empty,
    }
}

/// A block, a Swiss or a test is refused as `PublicKnockoutOfTournament.NotAKnockout`; a slug no
/// competition of the tournament has, or an archived competition's, as
/// `PublicKnockoutOfTournament.NoSuchCompetition`; and an address no tournament of the website
/// has been found at, or an archived tournament's, as
/// `PublicKnockoutOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicKnockoutOfTournamentHandler {
    type Query = PublicKnockoutOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `CompetitionPlayerId::bye`, `TournamentPlayerId::bye`,
    /// `CompetitionPlayer::is_bye` or `matches_of_kept` does, and each says why it does not.
    async fn handle(&self, query: &PublicKnockoutOfTournament) -> Result<KnockoutToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicKnockoutOfTournament.NoSuchTournament",
        )
        .await?;
        let knockout = competition_of_page(
            self.pages.as_ref(),
            &tournament,
            &query.slug,
            "knockout",
            CompetitionRefusals {
                no_such_competition: "PublicKnockoutOfTournament.NoSuchCompetition",
                not_of_kind: "PublicKnockoutOfTournament.NotAKnockout",
                sentence: "The competition is not a knockout.",
            },
        )
        .await?;
        let kept = self.games.games_kept(&knockout.id).await?;
        let usual = Sport::from_str(&tournament.sport)
            .map_err(as_refusal)?
            .usual_maximum_hoops();
        let shown = players_shown(
            self.pages.players_of(&knockout.id).await?,
            &tournament.address,
        );
        let nameless = PlayerInGame {
            address: tournament.address.clone(),
            ..PlayerInGame::default()
        };
        let named = |id: &str| {
            shown
                .get(id)
                .map_or_else(|| nameless.clone(), |each| each.player.clone())
        };
        let matches = matches_of_kept(&kept)?;
        let players = players_of_kept(&kept)?;
        // The round each game was played in, by the match of the draw it is in.
        let mut round_of: HashMap<String, usize> = HashMap::new();
        for each in &matches {
            for game in &each.games {
                round_of.insert(game.id().value().to_owned(), each.round + 1);
            }
        }
        let rounds = rounds_of_draw(&kept, &matches, &players, &shown);
        Ok(KnockoutToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            knockout: KnockoutOfPage {
                name: knockout.name,
                maximum_hoops: knockout.maximum_hoops.unwrap_or(Some(usual)),
                advantage: knockout.advantage,
            },
            usual_maximum_hoops: usual,
            rounds,
            // None is answered as withdrawn: a knockout's game cannot be, and a withdrawn
            // player's games there count, since each decided a match that stands.
            games: kept
                .games
                .iter()
                .filter(|game| !game.archived)
                .map(|game| GameOfKnockout {
                    id: game.id.clone(),
                    winner: named(&game.winner),
                    winner_score: game.winner_score.clone(),
                    loser: named(&game.loser),
                    loser_score: game.loser_score.clone(),
                    drawn: game.drawn,
                    added_at: game.added_at.unwrap_or(game.changed_at),
                    round: round_of.get(&game.id).copied(),
                })
                .collect(),
        })
    }
}

// Each player of the knockout as its pages show them, by the id its games name them by. A bye is
// nobody to show, and is not among the entries.
fn players_shown(
    players: Vec<PlayerOfPage>,
    tournament_address: &str,
) -> HashMap<String, PlayerOfKnockout> {
    players
        .into_iter()
        .map(|entered| {
            (
                entered.entry_id,
                PlayerOfKnockout {
                    player: PlayerInGame {
                        player_id: entered.player_id,
                        address: player_page_of(tournament_address, Some(&entered.slug)),
                        name: entered.name,
                        representing: entered.representing,
                        handicap: entered.handicap,
                        flag: entered.flag,
                    },
                    withdrawn: entered.withdrawn,
                },
            )
        })
        .collect()
}

// Worked out a round at a time, since where the draw's play has nobody in a later round, the round
// before says why.
fn rounds_of_draw(
    kept: &GamesKept,
    matches: &[Match],
    players: &[CompetitionPlayer],
    shown: &HashMap<String, PlayerOfKnockout>,
) -> Vec<RoundOfKnockout> {
    let typed: HashMap<&str, (&str, &str)> = kept
        .games
        .iter()
        .map(|game| {
            (
                game.id.as_str(),
                (game.winner_score.as_str(), game.loser_score.as_str()),
            )
        })
        .collect();
    let mut rounds: Vec<RoundOfKnockout> = Vec::new();
    let draw_rounds = kept.draw.as_ref().map_or(&[][..], |draw| &draw.rounds[..]);
    let placed_by_order = kept.draw.as_ref().is_some_and(|draw| draw.placed_by_order);
    for (round, best_of) in draw_rounds.iter().enumerate() {
        let before = round.checked_sub(1).and_then(|before| rounds.get(before));
        let mut answered = Vec::new();
        for (at, each) in matches
            .iter()
            .filter(|each| each.round == round)
            .enumerate()
        {
            // Where the draw's play has nobody, a place of the first round is a bye where a bye
            // was entered in it and empty where nothing was. In a losers knockout, whose places
            // are filled by order, a place nobody is in yet is not yet known, so one the play has
            // nobody for has a bye in it. A later place is empty where the match that fed it had
            // an empty place, since the draw is not yet full; otherwise it is a bye, fed by two
            // byes or by a bye and a player who withdrew before taking it, neither of which sends
            // anybody through.
            let nobody_at = |place: usize| match before {
                None => {
                    if placed_by_order || players.get(place).is_some_and(CompetitionPlayer::is_bye)
                    {
                        SideOfKnockout::Bye
                    } else {
                        SideOfKnockout::Empty
                    }
                }
                Some(before) => {
                    if before
                        .matches
                        .get(place)
                        .is_some_and(|fed| fed.sides.contains(&SideOfKnockout::Empty))
                    {
                        SideOfKnockout::Empty
                    } else {
                        SideOfKnockout::Bye
                    }
                }
            };
            let side_of = |side: &Side, place: usize| match side {
                Side::Nobody => nobody_at(place),
                _ => side_shown(side, shown),
            };
            let first_is =
                |id: &_| matches!(&each.sides[0], Side::Player(player) if player.id() == id);
            answered.push(MatchOfKnockout {
                sides: [
                    side_of(&each.sides[0], at * 2),
                    side_of(&each.sides[1], at * 2 + 1),
                ],
                games: each
                    .games
                    .iter()
                    .map(|game| {
                        let winner = usize::from(!first_is(game.winner()));
                        // The scores as typed come from what is kept: the play is worked out with
                        // placeholders, as only who won matters to it.
                        let (won, lost) = typed.get(game.id().value()).copied().unwrap_or(("", ""));
                        let scores = if winner == 0 {
                            [won.to_owned(), lost.to_owned()]
                        } else {
                            [lost.to_owned(), won.to_owned()]
                        };
                        GameOfMatch { winner, scores }
                    })
                    .collect(),
                winner: match &each.winner {
                    Side::Player(player) => Some(usize::from(!first_is(player.id()))),
                    _ => None,
                },
            });
        }
        rounds.push(RoundOfKnockout {
            best_of: *best_of,
            matches: answered,
        });
    }
    rounds
}
