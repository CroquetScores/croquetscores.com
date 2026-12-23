//! The export of the tournaments to a repository of their own, in `cli/export_tournaments.rs`: what
//! each tournament's file says, its players, teams, competitions, tests and games, as JSON.

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::PublicBlockOfTournament;
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::PublicKnockoutOfTournament;
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::{
    PlayerOfPlayers, PublicPlayersOfTournament, TeamOfPlayers,
};
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::{
    PlayerInGame, PublicSwissOfTournament,
};
use croquetscores_application::operations::tournaments::public_pages::public_team_summary_of_tournament::PublicTeamSummaryOfTournament;
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::PublicTestOfTournament;
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::CompetitionOfTournament;
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite;

use croquetscores_domain::refused::Refused;

use super::{ExportWorld, LAYOUT};

// What a file says, in the order it says it: a file is laid out the same way each run, with the
// same things in the same order, so that it changes only where what it says has changed. Written
// out here and not by a library, since the JSON values this crate makes elsewhere put an object's
// names in the order of the alphabet, and the way round that is a dependency the crate does not
// otherwise need.
pub(super) enum Said {
    Nothing,
    Flag(bool),
    Number(u32),
    Text(String),
    List(Vec<Said>),
    Thing(Vec<(&'static str, Said)>),
}

impl Said {
    pub(super) fn text(text: &str) -> Self {
        Self::Text(text.to_owned())
    }

    fn text_or_nothing(text: Option<&str>) -> Self {
        text.map_or(Self::Nothing, Self::text)
    }

    // Two spaces for each step in, and a line to each thing, so that a folder written by one run
    // is the same, byte for byte, as one written by another.
    pub(super) fn written(&self, depth: usize, into: &mut String) {
        match self {
            Self::Nothing => into.push_str("null"),
            Self::Flag(flag) => into.push_str(if *flag { "true" } else { "false" }),
            Self::Number(number) => into.push_str(&number.to_string()),
            Self::Text(text) => into.push_str(&serde_json::Value::from(text.as_str()).to_string()),
            // A list of nothing is closed on the line it opens.
            Self::List(said) if said.is_empty() => into.push_str("[]"),
            Self::List(said) => {
                into.push('[');
                for (at, each) in said.iter().enumerate() {
                    into.push_str(if at == 0 { "\n" } else { ",\n" });
                    into.push_str(&"  ".repeat(depth + 1));
                    each.written(depth + 1, into);
                }
                into.push('\n');
                into.push_str(&"  ".repeat(depth));
                into.push(']');
            }
            Self::Thing(said) => {
                into.push('{');
                for (at, (name, each)) in said.iter().enumerate() {
                    into.push_str(if at == 0 { "\n" } else { ",\n" });
                    into.push_str(&"  ".repeat(depth + 1));
                    into.push('"');
                    into.push_str(name);
                    into.push_str("\": ");
                    each.written(depth + 1, into);
                }
                into.push('\n');
                into.push_str(&"  ".repeat(depth));
                into.push('}');
            }
        }
    }
}

fn player_of(player: &PlayerOfPlayers) -> Said {
    Said::Thing(vec![
        ("playerId", Said::text(&player.player_id)),
        ("name", Said::text(&player.name)),
        ("worldRankingName", Said::text(&player.world_ranking_name)),
        (
            "handicap",
            Said::text_or_nothing(player.handicap.as_deref()),
        ),
        (
            "representing",
            Said::text_or_nothing(player.representing.as_deref()),
        ),
    ])
}

// One side of a game: which player, what they are called, and what they scored.
struct SideOfGame {
    player_id: String,
    pub(super) name: String,
    score: String,
}

impl SideOfGame {
    pub(super) fn of(player: &PlayerInGame, score: &str) -> Self {
        Self {
            player_id: player.player_id.clone(),
            name: player.name.clone(),
            score: score.to_owned(),
        }
    }
}

// A game as a file says it, the winner's side first.
struct PlayedGame {
    pub(super) id: String,
    sides: [SideOfGame; 2],
    drawn: bool,
    withdrawn: bool,
}

impl PlayedGame {
    pub(super) fn said(&self) -> Said {
        let sides = self.sides.iter().map(|side| {
            Said::Thing(vec![
                ("playerId", Said::text(&side.player_id)),
                ("name", Said::text(&side.name)),
                ("score", Said::text(&side.score)),
            ])
        });
        Said::Thing(vec![
            ("gameId", Said::text(&self.id)),
            ("players", Said::List(sides.collect())),
            ("drawn", Said::Flag(self.drawn)),
            ("withdrawn", Said::Flag(self.withdrawn)),
        ])
    }
}

fn games_said(games: &[PlayedGame]) -> Said {
    Said::List(games.iter().map(PlayedGame::said).collect())
}

// A knockout's games are said under the two who met, in the order they were played, so that a
// match is its games. The page's rounds are not used: a match of a draw not yet played has no
// games to say. The two are named as the first game they played has them, whichever won later.
fn matches_said(games: Vec<PlayedGame>) -> Said {
    let mut matches: Vec<([String; 2], Vec<PlayedGame>)> = Vec::new();
    for game in games {
        let mut met = [
            game.sides[0].player_id.clone(),
            game.sides[1].player_id.clone(),
        ];
        met.sort();
        match matches.iter_mut().find(|(those, _)| *those == met) {
            Some((_, played)) => played.push(game),
            None => matches.push((met, vec![game])),
        }
    }
    let said = matches.iter().map(|(_, played)| {
        let who = played[0].sides.iter().map(|side| {
            Said::Thing(vec![
                ("playerId", Said::text(&side.player_id)),
                ("name", Said::text(&side.name)),
            ])
        });
        Said::Thing(vec![
            ("players", Said::List(who.collect())),
            ("games", games_said(played)),
        ])
    });
    Said::List(said.collect())
}

// The last part of a competition's address, which is what its page is asked for by.
fn slug_of(competition: &CompetitionOfTournament) -> String {
    let found_at = competition.address.as_str();
    found_at
        .rsplit_once('/')
        .map_or(found_at, |(_, last)| last)
        .to_owned()
}

// A team as a file says it: its name, its short name, which the summary of the teams knows and the
// list of players does not, and its players, who have no handicap to say, since a team's player is
// not given one.
fn team_of(team: &TeamOfPlayers, short_name: Option<&str>) -> Said {
    let players = team.players.iter().map(|player| {
        Said::Thing(vec![
            ("playerId", Said::text(&player.player_id)),
            ("name", Said::text(&player.name)),
            ("worldRankingName", Said::text(&player.world_ranking_name)),
        ])
    });
    Said::Thing(vec![
        ("name", Said::text(&team.name)),
        ("shortName", Said::text_or_nothing(short_name)),
        ("players", Said::List(players.collect())),
    ])
}

// A test as a file says it: the two teams that met, the first team's first, the group it is in,
// what each match is the best of, and each match, the first team's player first, with its games.
// How the teams stand is left out, being worked out from the tests by whoever reads them.
async fn test_of(
    world: &dyn ExportWorld,
    website: &str,
    address: &str,
    competition: &CompetitionOfTournament,
) -> Result<Said, Failure> {
    let asked = PublicTestOfTournament {
        website: website.to_owned(),
        address: address.to_owned(),
        slug: slug_of(competition),
    };
    let read = world.mediator().query(asked).await?;
    let matches = read.matches.iter().map(|played| {
        let side = |at: usize, score: &str| SideOfGame {
            player_id: played.player_ids[at].clone(),
            name: played.sides[at].clone(),
            score: score.to_owned(),
        };
        let games: Vec<PlayedGame> = played
            .games
            .iter()
            .map(|game| PlayedGame {
                id: game.id.clone(),
                sides: [side(0, &game.scores[0]), side(1, &game.scores[1])],
                drawn: game.winner.is_none(),
                // A test's game cannot be withdrawn, and so none is said to be.
                withdrawn: false,
            })
            .collect();
        let who = (0..2).map(|at| {
            Said::Thing(vec![
                ("playerId", Said::text(&played.player_ids[at])),
                ("name", Said::text(&played.sides[at])),
            ])
        });
        Said::Thing(vec![
            ("players", Said::List(who.collect())),
            ("games", games_said(&games)),
        ])
    });
    let teams = read.test.teams.iter().map(|team| Said::text(&team.name));
    Ok(Said::Thing(vec![
        ("competitionId", Said::text(&competition.id)),
        ("teams", Said::List(teams.collect())),
        (
            "group",
            Said::text_or_nothing(competition.group.as_ref().map(|group| group.name.as_str())),
        ),
        ("bestOf", Said::Number(read.test.best_of)),
        ("matches", Said::List(matches.collect())),
    ]))
}

// Whether a competition was refused as being of another kind than the one asked for, which is how
// its kind is found: the tournament's list of them does not say it.
fn is_not_of_kind(failure: &Failure, code: &str) -> bool {
    failure
        .downcast_ref::<Refused>()
        .is_some_and(|refused| refused.code() == code)
}

// A competition is asked for as each kind in turn, and any refusal but that it is of another
// kind fails the run: a competition left out of a file would be lost from the folder's history
// without anyone being told.
async fn competition_of(
    world: &dyn ExportWorld,
    website: &str,
    address: &str,
    competition: &CompetitionOfTournament,
) -> Result<Said, Failure> {
    let slug = slug_of(competition);
    let mut said = vec![
        ("competitionId", Said::text(&competition.id)),
        ("name", Said::text(&competition.name)),
    ];

    let block = PublicBlockOfTournament {
        website: website.to_owned(),
        address: address.to_owned(),
        slug: slug.clone(),
    };
    match world.mediator().query(block).await {
        Ok(read) => {
            let mut games = Vec::new();
            for game in &read.games {
                let side = |id: &str, score: &str| {
                    let player = read.players.iter().find(|each| each.id == id);
                    player.map(|player| SideOfGame {
                        player_id: player.player_id.clone(),
                        name: player.name.clone(),
                        score: score.to_owned(),
                    })
                };
                // A game the page shows is not left out of the file: the folder keeps its
                // history, so a loss here would be permanent.
                let (Some(winner), Some(loser)) = (
                    side(&game.winner, &game.winner_score),
                    side(&game.loser, &game.loser_score),
                ) else {
                    let name = &competition.name;
                    return Err(format!("A game of {name} names a player it does not list.").into());
                };
                games.push(PlayedGame {
                    id: game.id.clone(),
                    sides: [winner, loser],
                    drawn: game.drawn,
                    withdrawn: game.withdrawn,
                });
            }
            said.push(("kind", Said::text("block")));
            said.push(("games", games_said(&games)));
            said.push(("bestOf", Said::Number(read.block.best_of)));
            return Ok(Said::Thing(said));
        }
        Err(failure) if is_not_of_kind(&failure, "PublicBlockOfTournament.NotABlock") => {}
        Err(failure) => return Err(failure),
    }

    let knockout = PublicKnockoutOfTournament {
        website: website.to_owned(),
        address: address.to_owned(),
        slug: slug.clone(),
    };
    match world.mediator().query(knockout).await {
        Ok(read) => {
            // A knockout's game cannot be withdrawn, and so none is said to be.
            let games = read.games.iter().map(|game| PlayedGame {
                id: game.id.clone(),
                sides: [
                    SideOfGame::of(&game.winner, &game.winner_score),
                    SideOfGame::of(&game.loser, &game.loser_score),
                ],
                drawn: game.drawn,
                withdrawn: false,
            });
            said.push(("kind", Said::text("knockout")));
            said.push(("matches", matches_said(games.collect())));
            return Ok(Said::Thing(said));
        }
        Err(failure) if is_not_of_kind(&failure, "PublicKnockoutOfTournament.NotAKnockout") => {}
        Err(failure) => return Err(failure),
    }

    let swiss = PublicSwissOfTournament {
        website: website.to_owned(),
        address: address.to_owned(),
        slug,
    };
    let read = world.mediator().query(swiss).await?;
    let games: Vec<PlayedGame> = read
        .games
        .iter()
        .map(|game| PlayedGame {
            id: game.id.clone(),
            sides: [
                SideOfGame::of(&game.winner, &game.winner_score),
                SideOfGame::of(&game.loser, &game.loser_score),
            ],
            drawn: game.drawn,
            withdrawn: game.withdrawn,
        })
        .collect();
    said.push(("kind", Said::text("swiss")));
    said.push(("games", games_said(&games)));
    Ok(Said::Thing(said))
}

// What the file of the tournament `listed` says, read by what its public pages are read by, so
// that nothing is published that a reader of those pages could not already see. A tournament
// played by teams has its teams and its tests in place of players and competitions.
pub(super) async fn file_of(
    world: &dyn ExportWorld,
    website: &str,
    listed: &TournamentOfWebsite,
) -> Result<String, Failure> {
    let asked = PublicPlayersOfTournament {
        website: website.to_owned(),
        address: listed.address.clone(),
    };
    let read = world.mediator().query(asked).await?;
    let mut said = vec![
        ("layout", Said::Number(LAYOUT)),
        ("tournamentId", Said::text(&listed.id)),
        ("name", Said::text(&read.tournament.name)),
        ("sport", Said::text(&listed.sport)),
        ("firstDay", Said::text(&listed.starts)),
        ("lastDay", Said::text(&listed.finishes)),
        ("country", Said::text(&listed.country)),
        ("region", Said::text_or_nothing(listed.region.as_deref())),
        ("national", Said::Flag(listed.national)),
        ("international", Said::Flag(listed.international)),
    ];
    if read.played_by_teams {
        let asked = PublicTeamSummaryOfTournament {
            website: website.to_owned(),
            address: listed.address.clone(),
        };
        let summary = world.mediator().query(asked).await?;
        let short_name_of = |name: &str| {
            summary
                .teams
                .iter()
                .find(|each| each.name == name)
                .map(|each| each.short_name.as_str())
        };
        said.push((
            "teams",
            Said::List(
                read.teams
                    .iter()
                    .map(|team| team_of(team, short_name_of(&team.name)))
                    .collect(),
            ),
        ));
        let mut tests = Vec::new();
        for competition in &read.tournament.competitions {
            tests.push(test_of(world, website, &listed.address, competition).await?);
        }
        said.push(("tests", Said::List(tests)));
    } else {
        said.push((
            "players",
            Said::List(read.players.iter().map(player_of).collect()),
        ));
        let mut competitions = Vec::new();
        for competition in &read.tournament.competitions {
            competitions.push(competition_of(world, website, &listed.address, competition).await?);
        }
        said.push(("competitions", Said::List(competitions)));
    }
    let mut text = String::new();
    Said::Thing(said).written(0, &mut text);
    text.push('\n');
    Ok(text)
}
