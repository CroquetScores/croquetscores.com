//! The script that exports the tournaments of croquet and of gateball to a folder of files, which
//! is a Git repository of its own (`export_tournaments_cli.feature`).
//!
//! It checks what it is told and the folder it is given, and writes a file for each public
//! tournament of the two websites, at its address, saying what the tournament is, who played in it
//! and what was played. A file is written only where it has changed, and whole or not at all, and
//! the file of a tournament no longer public is removed; then it says how many it wrote, left as
//! they were and removed. The folder is pulled from its remote, only forward, before anything is
//! written, and what the run changed is committed and pushed after. A failure is emailed to the
//! administrator. `--test` writes the files and calls no Git command. Only a tournament that has
//! changed since the last run is read, as a record kept in the folder's own Git directory tells,
//! unless `--all` says every one is. A tournament played by teams has its teams and its tests in
//! place of players and competitions. Refusing two tournaments at one address is not done, since
//! the feature has no rule that asks for it.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_block_of_tournament::PublicBlockOfTournament;
use croquetscores_application::operations::tournaments::public_knockout_of_tournament::PublicKnockoutOfTournament;
use croquetscores_application::operations::tournaments::public_players_of_tournament::{
    PlayerOfPlayers, PublicPlayersOfTournament, TeamOfPlayers,
};
use croquetscores_application::operations::tournaments::public_swiss_of_tournament::{
    PlayerInGame, PublicSwissOfTournament,
};
use croquetscores_application::operations::tournaments::public_team_summary_of_tournament::PublicTeamSummaryOfTournament;
use croquetscores_application::operations::tournaments::public_test_of_tournament::PublicTestOfTournament;
use croquetscores_application::operations::tournaments::tournament_fingerprints::TournamentFingerprints;
use croquetscores_application::operations::tournaments::tournament_for_readers::CompetitionOfTournament;
use croquetscores_application::operations::tournaments::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::tournaments_in_year::TournamentsInYear;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};

use croquetscores_domain::refused::Refused;
use url::Url;

use crate::backup_cli::{EmailToSend, escaped};
use crate::maintenance::Exit;

/// The websites whose tournaments are exported, and no other: a try website is left out because
/// everything entered on it may be removed at any time.
pub const WEBSITES_EXPORTED: [&str; 2] = ["croquetscores.com", "gateballscores.com"];

/// Which layout of a file this is. A reader of the files is told by it that the layout has
/// changed, and so does not have to notice.
pub const LAYOUT: u32 = 2;

/// What the script is told, as its settings give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportSettings {
    /// Who is told of a failure.
    pub administrator: String,
    /// Where `--folder` is read from where it is not a whole path.
    pub working_folder: PathBuf,
}

/// How a run of Git ended, and what it said as it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitEnded {
    pub code: i32,
    /// What it wrote as its answer, which is what is read.
    pub said: String,
    /// What it wrote as its complaint, which is only for saying why it failed.
    pub complaint: String,
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait ExportWorld: Send + Sync {
    /// Runs Git in `folder` with `args`, giving it `input` to read where there is some. Git
    /// running and failing is a [`GitEnded`].
    ///
    /// # Errors
    ///
    /// Where Git could not be run at all.
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded>;

    /// The application, which is asked what the public pages ask, so that a file says what a
    /// reader of those pages can see and no more. Only queries are asked of it.
    fn mediator(&self) -> &Mediator;

    /// Writes `text` to `path`, which is a name of the file's own until it is whole. Asked of the
    /// world, and not done here, so that what happens when writing fails can be seen.
    ///
    /// # Errors
    ///
    /// Where it cannot be written.
    fn write(&self, path: &Path, text: &str) -> std::io::Result<()>;

    /// Sends the email.
    ///
    /// # Errors
    ///
    /// Where it cannot.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure>;

    fn say(&self, line: &str);
}

// What a file says, in the order it says it: a file is laid out the same way each run, with the
// same things in the same order, so that it changes only where what it says has changed. Written
// out here and not by a library, since the JSON values this crate makes elsewhere put an object's
// names in the order of the alphabet, and the way round that is a dependency the crate does not
// otherwise need.
enum Said {
    Nothing,
    Flag(bool),
    Number(u32),
    Text(String),
    List(Vec<Said>),
    Thing(Vec<(&'static str, Said)>),
}

impl Said {
    fn text(text: &str) -> Self {
        Self::Text(text.to_owned())
    }

    fn text_or_nothing(text: Option<&str>) -> Self {
        text.map_or(Self::Nothing, Self::text)
    }

    // Two spaces for each step in, and a line to each thing, as the TypeScript site writes it, so
    // that a folder written by either site is the same, byte for byte.
    fn written(&self, depth: usize, into: &mut String) {
        match self {
            Self::Nothing => into.push_str("null"),
            Self::Flag(flag) => into.push_str(if *flag { "true" } else { "false" }),
            Self::Number(number) => into.push_str(&number.to_string()),
            Self::Text(text) => into.push_str(&serde_json::Value::from(text.as_str()).to_string()),
            // A list of nothing is closed on the line it opens, as the TypeScript site writes it.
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
    name: String,
    score: String,
}

impl SideOfGame {
    fn of(player: &PlayerInGame, score: &str) -> Self {
        Self {
            player_id: player.player_id.clone(),
            name: player.name.clone(),
            score: score.to_owned(),
        }
    }
}

// A game as a file says it, the winner's side first.
struct PlayedGame {
    id: String,
    sides: [SideOfGame; 2],
    drawn: bool,
    withdrawn: bool,
}

impl PlayedGame {
    fn said(&self) -> Said {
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

// A competition is asked for as each kind in turn, as the TypeScript site asks, and any refusal
// but that it is of another kind fails the run: a competition left out of a file would be lost
// from the folder's history without anyone being told.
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
async fn file_of(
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

// What was exported of a tournament, as the last run left it: where its file is, and the mark it
// had when it was read.
struct Recorded {
    address: String,
    fingerprint: String,
}

// Kept inside the folder's own Git directory, which is never committed, so that it goes with the
// clone it is true of: a folder that is cloned again, or has its files put back by hand, has no
// record, and so is exported whole rather than believed.
fn record_file(folder: &Path) -> PathBuf {
    folder.join(".git").join("export-record.json")
}

// Nothing where there is no record, or one that cannot be read, or one of another layout, which
// says nothing of what a file would say now: each of those is a reason to read every tournament.
fn recorded_in(folder: &Path) -> HashMap<String, Recorded> {
    let Ok(text) = std::fs::read_to_string(record_file(folder)) else {
        return HashMap::new();
    };
    let Ok(record) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };
    if record["layout"] != LAYOUT {
        return HashMap::new();
    }
    let Some(tournaments) = record["tournaments"].as_object() else {
        return HashMap::new();
    };
    tournaments
        .iter()
        .filter_map(|(id, recorded)| {
            Some((
                id.clone(),
                Recorded {
                    address: recorded["address"].as_str()?.to_owned(),
                    fingerprint: recorded["fingerprint"].as_str()?.to_owned(),
                },
            ))
        })
        .collect()
}

fn record_in(folder: &Path, tournaments: &BTreeMap<String, Recorded>) -> std::io::Result<()> {
    let tournaments: serde_json::Map<String, serde_json::Value> = tournaments
        .iter()
        .map(|(id, recorded)| {
            (
                id.clone(),
                serde_json::json!({
                    "address": recorded.address,
                    "fingerprint": recorded.fingerprint,
                }),
            )
        })
        .collect();
    let text = serde_json::json!({ "layout": LAYOUT, "tournaments": tournaments }).to_string();
    // A name of its own until it is whole, as the files are.
    let file = record_file(folder);
    let mut partial = file.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, &file)
}

// Each file is named from the folder by its tournament's address, so that it is found by whoever
// knows the page; and is nothing where the record says it is as it should be, and so was not read
// again.
struct Reading {
    wanted: Vec<(String, Option<String>)>,
    to_record: BTreeMap<String, Recorded>,
    read: usize,
}

// Every public tournament of the websites exported, each read unless the record says it is as it
// was.
async fn files_wanted(
    world: &dyn ExportWorld,
    folder: &Path,
    recorded: &HashMap<String, Recorded>,
) -> Result<Reading, Failure> {
    // What marks each tournament is read before anything of the tournaments is, so that whatever
    // is kept while they are read is newer than the mark and shows as a change the next time. Read
    // after, the mark could be of a change the file was made without, and that change would be
    // missed.
    let mut marks = HashMap::new();
    for website in WEBSITES_EXPORTED {
        let asked = TournamentFingerprints {
            website: website.to_owned(),
        };
        for each in world.mediator().query(asked).await? {
            marks.insert(each.id, each.fingerprint);
        }
    }
    let mut listings = Vec::new();
    for website in WEBSITES_EXPORTED {
        let years = TournamentYears {
            website: website.to_owned(),
            sport: None,
        };
        for year in world.mediator().query(years).await? {
            let in_year = TournamentsInYear {
                website: website.to_owned(),
                year: f64::from(year),
                chose: FilterChosen::default(),
                month: None,
            };
            for listed in world.mediator().query(in_year).await? {
                listings.push((website, listed));
            }
        }
    }

    // Read unless the record says it is as it was: the same mark and the same address, and a file
    // there. Anything that cannot be shown to be unchanged is read, so that a doubt is never
    // settled by leaving it.
    let mut to_record = BTreeMap::new();
    let mut to_read = Vec::new();
    for (website, listed) in &listings {
        let mark = marks.get(&listed.id);
        let unchanged = mark.is_some_and(|mark| {
            recorded.get(&listed.id).is_some_and(|before| {
                before.fingerprint == *mark
                    && before.address == listed.address
                    && folder.join(format!("{}.json", listed.address)).exists()
            })
        });
        if let Some(mark) = mark {
            to_record.insert(
                listed.id.clone(),
                Recorded {
                    address: listed.address.clone(),
                    fingerprint: mark.clone(),
                },
            );
        }
        to_read.push((!unchanged).then_some((*website, listed)));
    }
    let to_read_count = to_read.iter().flatten().count();
    let public = if listings.len() == 1 {
        "1 tournament is".to_owned()
    } else {
        format!("{} tournaments are", listings.len())
    };
    world.say(&format!("{public} public, and {to_read_count} to read."));

    let mut wanted = Vec::new();
    let mut read = 0;
    for ((_, listed), to_read_here) in listings.iter().zip(&to_read) {
        let name = format!("{}.json", listed.address);
        let Some((website, listed)) = to_read_here else {
            wanted.push((name, None));
            continue;
        };
        wanted.push((name, Some(file_of(world, website, listed).await?)));
        read += 1;
        // Said as it goes, so that a long read is seen to be going.
        if read % 25 == 0 || read == to_read_count {
            world.say(&format!("Read {read} of {to_read_count}."));
        }
    }
    Ok(Reading {
        wanted,
        to_record,
        read,
    })
}

// Written only where it would say something other than it does, so that a file whose tournament
// has not changed is left as it is, and a commit is of what changed. A name of its own until it is
// whole, so that the folder never holds half a file under the name of a whole one; what was begun
// is taken away where it could not be finished. Answers whether it was written, for the run to say
// how many were.
fn write_file(world: &dyn ExportWorld, path: &Path, text: &str) -> std::io::Result<bool> {
    if std::fs::read_to_string(path).is_ok_and(|before| before == text) {
        return Ok(false);
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let written = world
        .write(&partial, text)
        .and_then(|()| std::fs::rename(&partial, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written.map(|()| true)
}

// The files the folder could hold of a tournament, by their names from the folder: under a year
// of four digits, then a sport, as a tournament's address is, since only there is a file the
// script wrote. Whether it did is asked of each file before it is taken away.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the TypeScript site's script takes `.json` as it is written, and so does this"
)]
fn tournament_files_in(folder: &Path) -> std::io::Result<Vec<String>> {
    fn folders_in(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                found.push((name, entry.path()));
            }
        }
        Ok(found)
    }
    let mut found = Vec::new();
    for (year, year_folder) in folders_in(folder)? {
        if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        for (sport, sport_folder) in folders_in(&year_folder)? {
            for entry in std::fs::read_dir(sport_folder)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                // Anything but a folder, as the TypeScript site has it, so that a link to a file is
                // taken away as the file would be.
                if !entry.file_type()?.is_dir() && name.ends_with(".json") {
                    found.push(format!("{year}/{sport}/{name}"));
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

// Only a file that says it is of a tournament's layout is a tournament's to remove: one somebody
// else put under a year is theirs.
fn is_ours(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|said| said.get("layout").is_some_and(serde_json::Value::is_number))
}

// Takes away the file of each tournament no longer public, and the sport's and the year's folders
// it leaves empty, which would otherwise be left behind as folders of nothing. Answers how many
// were taken away, for the run to say.
fn remove_files_not_wanted(
    folder: &Path,
    wanted: &[(String, Option<String>)],
) -> std::io::Result<usize> {
    let mut removed = 0;
    for name in tournament_files_in(folder)? {
        let path = folder.join(&name);
        if wanted.iter().any(|(each, _)| *each == name) || !is_ours(&path) {
            continue;
        }
        std::fs::remove_file(&path)?;
        removed += 1;
        for empty in path.ancestors().skip(1).take(2) {
            if std::fs::read_dir(empty)?.next().is_none() {
                std::fs::remove_dir(empty)?;
            }
        }
    }
    Ok(removed)
}

// A count said as a person would say it, "1 tournament was" and "2 tournaments were", since the
// lines are read by whoever ran the script. The TypeScript site groups thousands with commas; no
// run has had a thousand of anything to say.
fn counted(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        format!("1 {one} was")
    } else {
        format!("{count} {many} were")
    }
}

// Why Git failed, for whoever reads the failure to act on: Git puts its reasons in its complaint,
// but some commands give them as their answer instead.
fn why_of(ended: &GitEnded) -> String {
    let complaint = ended.complaint.trim();
    if complaint.is_empty() {
        ended.said.trim().to_owned()
    } else {
        complaint.to_owned()
    }
}

// The branch the folder is on, and the commit the remote's branch of that name is at, or nothing
// where the remote does not have it yet: what is pushed to, and whether there is anything to push.
struct Pulled {
    branch: String,
    remote_head: String,
}

// Brings the folder's branch up to the remote's, where the remote has the branch: a remote that
// has nothing yet, as one does before the first push, has nothing to pull. Answers why where it
// could not.
async fn pull(world: &dyn ExportWorld, folder: &Path, remote: &str) -> Result<Pulled, String> {
    let git = |args: &'static [&'static str]| world.git(folder, args, None);
    let branch = git(&["symbolic-ref", "--short", "HEAD"])
        .await
        .map_err(|failure| failure.to_string())?;
    if branch.code != 0 {
        return Err("The folder is not on a branch.".to_owned());
    }
    let on = branch.said.trim();
    let heads = format!("refs/heads/{on}");
    let there = world
        .git(folder, &["ls-remote", "--heads", remote, &heads], None)
        .await
        .map_err(|failure| failure.to_string())?;
    if there.code != 0 {
        return Err(why_of(&there));
    }
    let remote_head = there
        .said
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned();
    let pulled = Pulled {
        branch: on.to_owned(),
        remote_head,
    };
    if pulled.remote_head.is_empty() {
        return Ok(pulled);
    }
    let ended = world
        .git(folder, &["pull", "--ff-only", remote, on], None)
        .await
        .map_err(|failure| failure.to_string())?;
    if ended.code != 0 {
        let why = why_of(&ended);
        return Err(if why.is_empty() {
            "The folder and its remote have each gone their own way.".to_owned()
        } else {
            why
        });
    }
    Ok(pulled)
}

// Whether `name` is where a tournament's file would be: a year of four digits, a sport, and a
// name of JSON.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the TypeScript site's script takes `.json` as it is written, and so does this"
)]
fn is_a_tournaments_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    matches!(parts.as_slice(), [year, sport, file]
        if year.len() == 4
            && year.bytes().all(|byte| byte.is_ascii_digit())
            && !sport.is_empty()
            && file.len() > ".json".len()
            && file.ends_with(".json"))
}

// The files the run is to commit, by their names from the folder, each once: what it wrote and
// removed, and what an earlier run wrote or removed and was stopped before committing, since both
// are the run's. Nothing else in the folder is, so somebody else's change is left as it was.
struct ToCommit {
    staged: Vec<String>,
    removed: Vec<String>,
}

async fn to_commit(
    world: &dyn ExportWorld,
    folder: &Path,
    wanted: &[(String, Option<String>)],
    written: &[String],
) -> Result<ToCommit, String> {
    // Without renames, so that each entry is one name: a rename is two, the second with no code
    // before it, and a file removed and another written that look alike would be read as one.
    let status = world
        .git(
            folder,
            &[
                "status",
                "--porcelain",
                "-z",
                "--untracked-files=all",
                "--no-renames",
            ],
            None,
        )
        .await
        .map_err(|failure| failure.to_string())?;
    if status.code != 0 {
        return Err(why_of(&status));
    }
    let is_wanted = |name: &str| wanted.iter().any(|(each, _)| each == name);
    // Each written by name as well, so that one Git will not stage, as one it is told to ignore
    // is, fails the run rather than being left out unsaid.
    let mut to_commit = ToCommit {
        staged: written.to_vec(),
        removed: Vec::new(),
    };
    for entry in status.said.split('\0') {
        let (Some(code), Some(name)) = (entry.get(..2), entry.get(3..)) else {
            continue;
        };
        let into = if is_wanted(name) {
            &mut to_commit.staged
        } else if code.contains('D') && is_a_tournaments_name(name) {
            &mut to_commit.removed
        } else {
            continue;
        };
        // A name can be in the status twice, removed and staged and then written again.
        if !into.iter().any(|each| each == name) {
            into.push(name.to_owned());
        }
    }
    Ok(to_commit)
}

// Ended by a nought, since a name may hold any other character, a new line among them.
fn listed(names: &[String]) -> String {
    names.iter().fold(String::new(), |mut listed, name| {
        listed.push_str(name);
        listed.push('\0');
        listed
    })
}

// The paths from the input, read literally, so that a name holding a character Git would read as
// a pattern is never taken for others; the TypeScript site's Git is told the same by its world.
const FROM_INPUT: [&str; 3] = [
    "--literal-pathspecs",
    "--pathspec-from-file=-",
    "--pathspec-file-nul",
];

// Stages what the run is to commit, and commits only that, so that what somebody else had staged
// is not swept in. Answers how many files the commit was of, or nothing where there were none.
async fn commit(
    world: &dyn ExportWorld,
    folder: &Path,
    to_commit: &ToCommit,
    message: &str,
) -> Result<usize, String> {
    let ToCommit { staged, removed } = to_commit;
    let ran = |ended: std::io::Result<GitEnded>| -> Result<(), String> {
        let ended = ended.map_err(|failure| failure.to_string())?;
        if ended.code == 0 {
            Ok(())
        } else {
            Err(why_of(&ended))
        }
    };
    if !staged.is_empty() {
        let [literal, from, nul] = FROM_INPUT;
        let args = [literal, "add", from, nul];
        ran(world.git(folder, &args, Some(&listed(staged))).await)?;
    }
    if !removed.is_empty() {
        let [literal, from, nul] = FROM_INPUT;
        let args = [
            literal,
            "rm",
            "--cached",
            "--ignore-unmatch",
            "-q",
            from,
            nul,
        ];
        ran(world.git(folder, &args, Some(&listed(removed))).await)?;
    }
    let every: Vec<String> = staged.iter().chain(removed).cloned().collect();
    if every.is_empty() {
        return Ok(0);
    }
    let [literal, from, nul] = FROM_INPUT;
    let args = [literal, "commit", "--only", "-m", message, from, nul];
    ran(world.git(folder, &args, Some(&listed(&every))).await)?;
    Ok(every.len())
}

const USAGE: &str = "Usage: export:tournaments --folder <folder> [--test] [--all]";

// What the command line said: the folder, whether Git is left alone, so that the files are written
// and no more, and whether every tournament is read and not only those that have changed; or what
// was wrong with what it said.
enum Told<'a> {
    Folder {
        folder: &'a str,
        test: bool,
        all: bool,
    },
    NoFolder,
    Mistake(String),
}

fn told_by(args: &[String]) -> Told<'_> {
    let mut folder = None;
    let mut test = false;
    let mut all = false;
    let mut at = 0;
    while let Some(arg) = args.get(at) {
        if arg == "--test" || arg == "--all" {
            test |= arg == "--test";
            all |= arg == "--all";
            at += 1;
            continue;
        }
        if arg != "--folder" {
            return Told::Mistake(format!("{arg} is not known."));
        }
        match args.get(at + 1) {
            Some(value) if !value.starts_with("--") => folder = Some(value.as_str()),
            _ => return Told::NoFolder,
        }
        at += 2;
    }
    folder.map_or(Told::NoFolder, |folder| Told::Folder { folder, test, all })
}

// What stands in for an address Git said in a failure, whether it was the remote's or not.
const THE_REMOTE: &str = "(the remote)";

// Each place in `text` where `found` finds what is to be hidden is replaced by what it answers
// with, trying each place in turn as a pattern replaced throughout would. Written out here, and not
// as patterns as the TypeScript site has them, since a library of patterns is a dependency this
// crate does not otherwise need for two of them.
fn hidden_where(text: &str, found: impl Fn(&[char]) -> Option<(usize, &'static str)>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut said = String::new();
    let mut at = 0;
    while at < chars.len() {
        if let Some((taken, instead)) = found(&chars[at..]) {
            said.push_str(instead);
            at += taken;
        } else {
            said.push(chars[at]);
            at += 1;
        }
    }
    said
}

// What the TypeScript site's patterns count as a space, which is not quite what Rust counts as
// whitespace, so that the two hide the same text.
fn is_a_space(each: char) -> bool {
    each == '\u{feff}' || (each.is_whitespace() && each != '\u{85}')
}

// How many of `chars`, from the first, are none of `not`, and not a space.
fn none_of(chars: &[char], not: &[char]) -> usize {
    chars
        .iter()
        .take_while(|each| !is_a_space(**each) && !not.contains(each))
        .count()
}

// `text` with the remote's address, and any password in any address, left out: Git says where it
// could not reach, and an address may hold a password. The password and the host, with its port
// and without, are hidden on their own as well as the whole address, the longest first, since a
// failure may say the host without the rest. That is a little more than the TypeScript site hides,
// which leaves a host without its port said. The name before the password is not hidden, since one
// such as "git" is a word Git's own failures say; and so this is not `without_address`, which hides
// it. What is hidden after that is whatever an address said that this was not told
// of: who is signed in, after "//" and before "@", and an address written as "who@host:".
fn without_remote(text: &str, address: Option<&str>) -> String {
    let mut said = text.to_owned();
    if let Some(address) = address.filter(|address| !address.is_empty()) {
        let mut hidden = vec![address.to_owned()];
        // Not an address of the kind with parts where it cannot be read as one, and so hidden whole.
        if let Ok(url) = Url::parse(address) {
            let hostname = url.host_str().unwrap_or_default();
            let host = url
                .port()
                .map_or_else(|| hostname.to_owned(), |port| format!("{hostname}:{port}"));
            for part in [url.password().unwrap_or_default(), &host, hostname] {
                // As it was written and as an address spells it, since a failure may say either.
                let decoded = percent_encoding::percent_decode_str(part)
                    .decode_utf8_lossy()
                    .into_owned();
                for each in [decoded, part.to_owned()] {
                    if !each.is_empty() && !hidden.contains(&each) {
                        hidden.push(each);
                    }
                }
            }
        }
        hidden.sort_by_key(|part| std::cmp::Reverse(part.len()));
        for part in &hidden {
            said = said.replace(part.as_str(), THE_REMOTE);
        }
    }
    let said = hidden_where(&said, |rest| {
        let who = none_of(rest.get(2..)?, &['/', '@']);
        (rest.starts_with(&['/', '/']) && rest.get(2 + who) == Some(&'@'))
            .then_some((2 + who + 1, "//(hidden)@"))
    });
    hidden_where(&said, |rest| {
        let who = none_of(rest, &['@', '/', ':', '\'']);
        let host_at = who + 1;
        let host = none_of(rest.get(host_at..)?, &[':', '/', '\'']);
        (who > 0
            && rest.get(who) == Some(&'@')
            && host > 0
            && rest.get(host_at + host) == Some(&':'))
        .then_some((host_at + host + 1, "(hidden):"))
    })
}

// What a failure is said with, and who it is emailed to: the remote's address, once it is known,
// is what is hidden from both.
struct Failing<'a> {
    world: &'a dyn ExportWorld,
    administrator: &'a str,
    remote_address: Option<String>,
}

impl Failing<'_> {
    fn safe(&self, text: &str) -> String {
        without_remote(text, self.remote_address.as_deref())
    }

    // Says that the run failed, at which step and why, and emails the administrator the same,
    // since the script is run by a scheduler that nobody is watching.
    async fn failed(&self, step: &str, why: Option<&str>) -> Exit {
        let mut paragraphs = vec![
            "The export failed.".to_owned(),
            format!("The failure was {step}."),
        ];
        if let Some(why) = why {
            paragraphs.push(format!("Why: {}", self.safe(why)));
        }
        for each in &paragraphs {
            self.world.say(each);
        }
        let email = EmailToSend {
            to: self.administrator.to_owned(),
            // WARNING first, so that it stands out in an inbox.
            subject: "WARNING: Croquet Scores tournament export FAILED".to_owned(),
            body: paragraphs
                .iter()
                .map(|each| format!("<p>{}</p>", escaped(each)))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        if let Err(failure) = self.world.send(&email).await {
            self.world.say(&format!(
                "The administrator could not be told: {}",
                self.safe(&failure.to_string())
            ));
        }
        // A failure, whether or not the administrator could be told of it.
        Exit::Failure
    }
}

// Writes each file wanted that was read, and answers the names of those that changed.
fn write_wanted(
    world: &dyn ExportWorld,
    folder: &Path,
    wanted: &[(String, Option<String>)],
) -> std::io::Result<Vec<String>> {
    let mut written = Vec::new();
    for (name, contents) in wanted {
        // Not read, since the record says it is as it should be.
        let Some(contents) = contents else {
            continue;
        };
        if write_file(world, &folder.join(name), contents)? {
            written.push(name.clone());
        }
    }
    Ok(written)
}

// What a run did, as it is said and committed: how many tournaments were written, how many were
// already as they should be, and how many files were removed.
struct Counts {
    written: String,
    already: String,
    removed: String,
}

fn counts_of(wanted: usize, written: usize, removed: usize) -> Counts {
    let already = wanted - written;
    let it = if already == 1 { "it" } else { "they" };
    Counts {
        written: counted(written, "tournament", "tournaments"),
        already: format!(
            "{} already as {it} should be",
            counted(already, "tournament", "tournaments")
        ),
        removed: counted(removed, "file", "files"),
    }
}

// Pushes the folder to `remote` where it has a commit the remote does not, and says what was done.
async fn pushed(
    world: &dyn ExportWorld,
    folder: &Path,
    failing: &Failing<'_>,
    remote: &str,
    pulled: &Pulled,
    committed: usize,
) -> Exit {
    // Pushed where the folder has a commit the remote does not, which is one an earlier run made
    // and could not push as much as this run's own.
    let head = world
        .git(folder, &["rev-parse", "--verify", "-q", "HEAD"], None)
        .await
        .ok()
        .filter(|ended| ended.code == 0)
        .map(|ended| ended.said.trim().to_owned());
    if head.is_none_or(|head| head == pulled.remote_head) {
        if committed == 0 {
            world.say("There was nothing to commit.");
        }
        return Exit::Success;
    }
    match world
        .git(folder, &["push", remote, &pulled.branch], None)
        .await
    {
        Ok(pushed) if pushed.code == 0 => {}
        Ok(pushed) => {
            return failing
                .failed("pushing the folder", Some(&why_of(&pushed)))
                .await;
        }
        Err(failure) => {
            return failing
                .failed("pushing the folder", Some(&failure.to_string()))
                .await;
        }
    }
    world.say("The files were pushed.");
    Exit::Success
}

// The remote the folder publishes to, and what pulling from it brought, where it is a Git
// repository with a remote that pulls forward; or the exit of a run that failed for want of one.
async fn published_by(
    world: &dyn ExportWorld,
    folder: &Path,
    failing: &mut Failing<'_>,
) -> Result<(String, Pulled), Exit> {
    if !folder.join(".git").exists() {
        return Err(failing
            .failed("that the folder is not a Git repository", None)
            .await);
    }
    let remotes = match world.git(folder, &["remote"], None).await {
        Ok(remotes) => remotes,
        Err(failure) => {
            return Err(failing
                .failed(
                    "asking the folder for its remote",
                    Some(&failure.to_string()),
                )
                .await);
        }
    };
    let names: Vec<&str> = remotes
        .said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    // Origin where there is one, since that is what Git calls the remote a folder was cloned
    // from and pushes to unless told otherwise; Git lists the others by name, not by which
    // matters.
    let remote = match names
        .iter()
        .find(|name| **name == "origin")
        .or(names.first())
    {
        Some(remote) if remotes.code == 0 => (*remote).to_owned(),
        _ => return Err(failing.failed("that the folder has no remote", None).await),
    };
    // Where Git cannot say it, a failure is hidden by what an address looks like instead.
    failing.remote_address = world
        .git(folder, &["remote", "get-url", &remote], None)
        .await
        .ok()
        .filter(|address| address.code == 0)
        .map(|address| address.said.trim().to_owned());

    // Pulled before anything is written, so that what is written is laid over what is
    // published; and only forward, since a merge made with nobody looking is somebody's files
    // quietly changed.
    let pulled = match pull(world, folder, &remote).await {
        Ok(pulled) => pulled,
        Err(why) => return Err(failing.failed("pulling the folder", Some(&why)).await),
    };
    Ok((remote, pulled))
}

/// The script's work, with the arguments as the command line gives them: checks that the folder it
/// is told is there, is a Git repository and has a remote, and says where it is not; pulls the
/// folder from its remote, only forward; then writes each public tournament of the websites
/// exported that has changed since the last run, or every one with `--all`, to a file of the folder
/// where it has changed, and removes the file of each that is no longer public; then says how many
/// it wrote, left as they were and removed; and commits what it changed, and pushes it. With
/// `--test` it does all of that but what is Git's, which is the repository, its remote, the pull,
/// the commit and the push, and keeps no record, and says it was a test. A failure is said, and
/// emailed to the administrator, but not a mistake in what the script is told, which is said only
/// to whoever typed it.
///
/// # Panics
///
/// Where a query sent to the mediator panics, as `Mediator::query` says it can.
pub async fn run_export_tournaments(
    args: &[String],
    settings: &ExportSettings,
    world: &dyn ExportWorld,
) -> Exit {
    let (folder, test, all) = match told_by(args) {
        Told::Mistake(mistake) => {
            world.say(&mistake);
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::NoFolder => {
            world.say("The folder is needed: --folder says where the files are written.");
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::Folder { folder, test, all } => (settings.working_folder.join(folder), test, all),
    };
    let mut failing = Failing {
        world,
        administrator: &settings.administrator,
        remote_address: None,
    };

    // Not made where it is not there: files written to a folder made for a mistyped name would be
    // a second place they were quietly kept.
    if !folder.is_dir() {
        return failing.failed("that the folder is not there", None).await;
    }
    // Said once and in one place what a test leaves alone: every call of Git, which is the
    // repository, its remote, the pull, and the staging, the commit and the push, so that the files
    // can be looked at without publishing them.
    let published = if test {
        None
    } else {
        match published_by(world, &folder, &mut failing).await {
            Ok(published) => Some(published),
            Err(exit) => return exit,
        }
    };

    // Read before anything is written, so that a tournament that cannot be read fails the run with
    // nothing changed. A test leaves the folder's Git directory alone with the rest of Git, and so
    // keeps no record and reads every tournament.
    let recorded = if test || all {
        HashMap::new()
    } else {
        recorded_in(&folder)
    };
    let read_result = match files_wanted(world, &folder, &recorded).await {
        Ok(read_result) => read_result,
        Err(failure) => {
            return failing
                .failed("reading the tournaments", Some(&failure.to_string()))
                .await;
        }
    };
    let wanted = &read_result.wanted;
    let written = match write_wanted(world, &folder, wanted) {
        Ok(written) => written,
        Err(failure) => {
            return failing
                .failed("writing a file", Some(&failure.to_string()))
                .await;
        }
    };
    // Taken away only once every file has been written: a file taken away cannot be told from one
    // whose tournament was archived, and so waits for a run that finished.
    let removed = match remove_files_not_wanted(&folder, wanted) {
        Ok(removed) => removed,
        Err(failure) => {
            return failing
                .failed("removing a file", Some(&failure.to_string()))
                .await;
        }
    };

    // Recorded once every file is as it should be, and not before: a run that stopped part way has
    // recorded nothing, and so the next reads what this one did not reach. Only the files are what
    // is believed, so a record that cannot be kept costs a longer next run and never a missed
    // change.
    if !test && let Err(failure) = record_in(&folder, &read_result.to_record) {
        world.say(&format!("The record could not be kept: {failure}"));
    }

    let Counts {
        written: written_count,
        already,
        removed,
    } = counts_of(wanted.len(), written.len(), removed);
    world.say(&format!(
        "{} read.",
        counted(read_result.read, "tournament", "tournaments")
    ));
    world.say(&format!("{written_count} written."));
    world.say(&format!("{already}."));
    world.say(&format!("{removed} removed."));
    let Some((remote, pulled)) = published else {
        world.say("This was a test run: no Git command was run.");
        return Exit::Success;
    };

    let to_commit = match to_commit(world, &folder, wanted, &written).await {
        Ok(to_commit) => to_commit,
        Err(why) => return failing.failed("committing the folder", Some(&why)).await,
    };
    let message = format!(
        "Export the tournaments that are public now\n\n{written_count} written, {already}, and {removed} \
         removed, because the tournaments are no longer public.\n\nMade by the script that exports \
         the tournaments of both websites, from what their public pages show, and not by hand."
    );
    let committed = match commit(world, &folder, &to_commit, &message).await {
        Ok(committed) => committed,
        Err(why) => return failing.failed("committing the folder", Some(&why)).await,
    };
    if committed > 0 {
        world.say(&format!("Committed {committed} files."));
    }

    pushed(world, &folder, &failing, &remote, &pulled, committed).await
}
