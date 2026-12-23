//! A test of a tournament played by teams, as its pages show it to anybody: its two teams, its
//! matches and its games.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GameKept,
};
use crate::operations::tournaments::its_competitions::outcome_of_match::{
    GameOfMatch, outcome_of_match,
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
    PeopleOfTournament, TeamOfTournamentPage, TournamentPages,
};

/// The test found by `slug` in the tournament of the website being read found at `address`, now
/// or before, as its pages show it. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicTestOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-tests".
    pub address: String,
    /// The test's slug, as "aus-v-eng".
    pub slug: String,
}

/// One game of a match of a test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfTestMatch {
    /// What the game is kept by, which never changes.
    pub id: String,
    /// The first side's score and the second's, as they were typed.
    pub scores: [String; 2],
    /// Which side won it, 0 for the first and 1 for the second, or nothing where it was drawn.
    pub winner: Option<usize>,
}

/// A match of a test, between a player of each team: its first side always the first team's
/// player, and its second the second team's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchOfTest {
    /// Each side's player by their name.
    pub sides: [String; 2],
    /// What the tournament keeps each side's player by, in the sides' order.
    pub player_ids: [String; 2],
    /// Its games in use, oldest first.
    pub games: Vec<GameOfTestMatch>,
    /// Which side won it once decided, 0 or 1; nothing before, or where it was shared.
    pub winner: Option<usize>,
}

/// One team of a test, and what its players have in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TeamOfTest {
    /// What it is called now.
    pub name: String,
    /// What it is known for short as now, as "AUS".
    pub short_name: String,
    /// The matches its players have won in the test, each once it is decided.
    pub matches: usize,
    /// The games its players have won in the test.
    pub games: usize,
    /// The points its players have scored in the test.
    pub hoops: u64,
}

/// One of a test's games, as its order of play shows it, its scores as they were typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOfTest {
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
    /// When it was added, which a correction does not move.
    pub added_at: ReadOnlyDate,
}

/// What the test is played as, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestOfPage {
    /// Its two teams, the first team first.
    pub teams: [TeamOfTest; 2],
    /// How many games each of its matches is the best of.
    pub best_of: u32,
}

/// A test as its pages show it, and the tournament it is a section of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// The test.
    pub test: TestOfPage,
    /// Each match played, in the order its first game was added.
    pub matches: Vec<MatchOfTest>,
    /// Every game of it in use, in the order they were added.
    pub games: Vec<GameOfTest>,
}

impl Query for PublicTestOfTournament {
    type Answer = TestToRead;
}

/// What a test's pages are read by: the read models alone. Its rules, its teams and who plays for
/// them are kept, and so are its games; its matches are worked out here from the games, since each
/// depends on the games before it.
pub struct PublicTestOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    games: Arc<dyn CompetitionGames>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicTestOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicTestOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicTestOfTournamentHandler {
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

// The points of a score as it was typed, which are the digits it begins with.
fn points_of(typed: &str) -> Result<u64, Failure> {
    Ok(Score::kept(typed, false).map_err(as_refusal)?.points())
}

// The matches among `games`, in the order the first game of each was added, each between the two
// players who play it, the first team's on the first side, as `is_first` says. A match is won by
// the side `outcome_of_match` says has won it, and by neither before it is decided or where it is
// shared.
fn matches_of(
    games: &[&GameKept],
    is_first: impl Fn(&str) -> bool,
    name_of: impl Fn(&str) -> String,
    id_of: impl Fn(&str) -> String,
    best_of: u32,
) -> Vec<MatchOfTest> {
    let mut pairs: Vec<([&str; 2], Vec<&GameKept>)> = Vec::new();
    for game in games {
        let sides = if is_first(&game.winner) {
            [game.winner.as_str(), game.loser.as_str()]
        } else {
            [game.loser.as_str(), game.winner.as_str()]
        };
        match pairs.iter_mut().find(|(pair, _)| *pair == sides) {
            Some((_, played)) => played.push(game),
            None => pairs.push((sides, vec![game])),
        }
    }
    pairs
        .into_iter()
        .map(|(sides, played)| {
            let side_of = |player: &str| usize::from(player != sides[0]);
            let decided_by: Vec<GameOfMatch<'_>> = played
                .iter()
                .map(|game| GameOfMatch {
                    winner: &game.winner,
                    drawn: game.drawn,
                })
                .collect();
            let outcome = outcome_of_match(&decided_by, sides[0], sides[1], best_of);
            MatchOfTest {
                sides: [name_of(sides[0]), name_of(sides[1])],
                player_ids: [id_of(sides[0]), id_of(sides[1])],
                games: played
                    .iter()
                    .map(|game| {
                        let winner = side_of(&game.winner);
                        let (won, lost) = (game.winner_score.clone(), game.loser_score.clone());
                        GameOfTestMatch {
                            id: game.id.clone(),
                            scores: if winner == 0 {
                                [won, lost]
                            } else {
                                [lost, won]
                            },
                            winner: (!game.drawn).then_some(winner),
                        }
                    })
                    .collect(),
                winner: outcome.winner.map(side_of),
            }
        })
        .collect()
}

/// A block, a knockout or a Swiss is refused as `PublicTestOfTournament.NotATest`; a slug no
/// competition of the tournament has, or an archived competition's, as
/// `PublicTestOfTournament.NoSuchCompetition`; and an address no tournament of the website has
/// been found at, or an archived tournament's, as `PublicTestOfTournament.NoSuchTournament`.
#[async_trait]
impl QueryHandler for PublicTestOfTournamentHandler {
    type Query = PublicTestOfTournament;

    async fn handle(&self, query: &PublicTestOfTournament) -> Result<TestToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicTestOfTournament.NoSuchTournament",
        )
        .await?;
        let test = competition_of_page(
            self.pages.as_ref(),
            &tournament,
            &query.slug,
            "test",
            CompetitionRefusals {
                no_such_competition: "PublicTestOfTournament.NoSuchCompetition",
                not_of_kind: "PublicTestOfTournament.NotATest",
                sentence: "The competition is not a test.",
            },
        )
        .await?;
        let kept = self.games.games_kept(&test.id).await?;
        let games: Vec<&GameKept> = kept.games.iter().filter(|game| !game.archived).collect();
        // A test's teams and rules are kept with it, so one without is one the read models were
        // made before they were kept.
        let shape = self
            .pages
            .competitions_in_use(&tournament.id)
            .await?
            .into_iter()
            .find(|each| each.id == test.id);
        let (Some(first), Some(second), Some(best_of)) = (
            shape.as_ref().and_then(|shape| shape.first_team.clone()),
            shape.as_ref().and_then(|shape| shape.second_team.clone()),
            test.best_of,
        ) else {
            return Err(format!(
                "The test {} has no teams or rules kept: the read models are to be made again.",
                test.id
            )
            .into());
        };

        let people = self.pages.people_of(&tournament.id).await?;
        let who = team_players_by_id(&people, &tournament.address);
        let nameless = PlayerInGame {
            address: tournament.address.clone(),
            ..PlayerInGame::default()
        };
        let shown = |player: &str| {
            who.get(player)
                .map_or_else(|| nameless.clone(), |(_, shown)| shown.clone())
        };
        let is_first = |player: &str| who.get(player).is_some_and(|(team, _)| team.id == first);
        let names_of = |id: &str| team_of_test(&people.teams, id);

        let matches = matches_of(
            &games,
            is_first,
            |player| shown(player).name,
            |player| shown(player).player_id,
            best_of,
        );
        // A match counts for the team whose player won it, once it is decided, its first side
        // always being the first team's.
        let mut teams = [names_of(&first), names_of(&second)];
        for (side, team) in teams.iter_mut().enumerate() {
            team.matches = matches
                .iter()
                .filter(|each| each.winner == Some(side))
                .count();
        }
        for game in &games {
            let winners = usize::from(!is_first(&game.winner));
            teams[winners].hoops += points_of(&game.winner_score)?;
            teams[1 - winners].hoops += points_of(&game.loser_score)?;
            if !game.drawn {
                teams[winners].games += 1;
            }
        }

        Ok(TestToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            test: TestOfPage { teams, best_of },
            matches,
            games: games
                .iter()
                .map(|game| GameOfTest {
                    id: game.id.clone(),
                    winner: shown(&game.winner),
                    winner_score: game.winner_score.clone(),
                    loser: shown(&game.loser),
                    loser_score: game.loser_score.clone(),
                    drawn: game.drawn,
                    // When it was added, which a correction does not move, as the order of play is
                    // told by it. A game kept before that was held is told by when it last
                    // changed, as a block's games are.
                    added_at: game.added_at.unwrap_or(game.changed_at),
                })
                .collect(),
        })
    }
}

// Players of every team by their own ids, which a test's games name them by, archived ones among
// them, since a game an archived player played still counts for their team. A team player is known
// by their team: its name stands for what they represent and its flag is theirs.
fn team_players_by_id<'a>(
    people: &'a PeopleOfTournament,
    address: &str,
) -> HashMap<&'a str, (&'a TeamOfTournamentPage, PlayerInGame)> {
    let mut who: HashMap<&str, (&TeamOfTournamentPage, PlayerInGame)> = HashMap::new();
    for team in &people.teams {
        for player in &team.players {
            who.insert(
                &player.player_id,
                (
                    team,
                    PlayerInGame {
                        player_id: player.player_id.clone(),
                        name: player.name.clone(),
                        representing: Some(team.name.clone()),
                        handicap: None,
                        flag: team.flag.clone(),
                        address: player_page_of(address, player.slug.as_deref()),
                    },
                ),
            );
        }
    }
    who
}

// A team by its names, as they are now.
fn team_of_test(teams: &[TeamOfTournamentPage], id: &str) -> TeamOfTest {
    teams
        .iter()
        .find(|team| team.id == id)
        .map_or_else(TeamOfTest::default, |team| TeamOfTest {
            name: team.name.clone(),
            short_name: team.short_name.clone(),
            ..TeamOfTest::default()
        })
}
