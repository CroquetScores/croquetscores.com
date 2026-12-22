//! The steps of the tournament's features, carried out against
//! `src/crates/domain/src/tournaments/tournament.rs`. Not a harness of cargo's: cucumber reads the
//! features and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The world, and what more than one family of steps uses, are here; the steps of the tournament
//! itself, and of its players, competitions, teams and tests, are in the modules under `support/`,
//! since one file of 7,000 lines was too long to read.
use crate::support::aggregate_features;
#[path = "support/asked.rs"]
mod asked;
#[path = "support/competitions.rs"]
mod competitions;
#[path = "support/happened.rs"]
mod happened;
#[path = "support/players.rs"]
mod players;
#[path = "support/recorded.rs"]
mod recorded;
#[path = "support/stream.rs"]
mod stream;
#[path = "support/teams.rs"]
mod teams;
#[path = "support/tests.rs"]
mod tests;
#[path = "support/to_be.rs"]
mod to_be;
#[path = "support/world_ranking_renames.rs"]
mod world_ranking_renames;

// What the families of steps in `support/` share of the tournament's own steps.
use happened::updated_with;
use recorded::first_recorded_is;

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{Event, Maybe};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::{Slug, SlugError};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{Team, TeamId};
use croquetscores_domain::tournaments::team_player::TeamPlayer;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, TestPlayed, Tournament, TournamentDetails,
    TournamentError, TournamentId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDrawError;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_name::TournamentName;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use croquetscores_domain::tournaments::value_objects::website::{Site, Website, WebsiteError};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::World;

/// What a scenario says of a tournament, each part written as the feature writes it. What it leaves
/// unsaid is a tournament that is well made, so that what is refused is only ever what the scenario
/// named. The region and the subtitle are each `Maybe`, as `CompetitionRulesSaid` says its
/// maximum of hoops: `Absent` where the scenario says nothing of it, `Null` where it says there is
/// none, and `Value` where it says which.
#[derive(Debug, Default, Clone)]
struct Said {
    website: Option<String>,
    name: Option<String>,
    starts: Option<i64>,
    finishes: Option<i64>,
    format: Option<String>,
    sport: Option<String>,
    country: Option<String>,
    region: Maybe<String>,
    subtitle: Maybe<String>,
    level_tests_drawn: Option<bool>,
    national: Option<bool>,
    international: Option<bool>,
}

/// The details of a tournament, made and owned, to be borrowed as `TournamentDetails`.
struct Made {
    website: Website,
    name: TournamentName,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    format: TournamentFormat,
    sport: Sport,
    country: Country,
    region: Option<String>,
    subtitle: Option<TournamentSubtitle>,
    level_tests_drawn: Option<bool>,
    national: Option<bool>,
    international: Option<bool>,
}

impl Made {
    fn details(&self) -> TournamentDetails<'_> {
        TournamentDetails {
            name: &self.name,
            starts: self.starts,
            finishes: self.finishes,
            format: self.format,
            sport: self.sport,
            country: &self.country,
            region: self.region.as_deref(),
            subtitle: self.subtitle.as_ref(),
            level_tests_drawn: self.level_tests_drawn,
            national: self.national,
            international: self.international,
        }
    }
}

const SPRING_OPEN_STARTS: i64 = 1_790_985_600_000; // 3 October 2026
const SPRING_OPEN_FINISHES: i64 = 1_791_158_400_000; // 5 October 2026

/// A refusal the tournament's steps compare by its code: a value object's and the tournament's.
/// The scenarios assert the code and never the wording (`AI.md` section 3), so only a refusal
/// that has a code can be read for one.
trait Refusal {
    /// The code the refusal is known by.
    fn code(&self) -> &'static str;
}

impl<C: Code> Refusal for ValidationError<C> {
    fn code(&self) -> &'static str {
        ValidationError::code(self).as_str()
    }
}

impl Refusal for TournamentError {
    fn code(&self) -> &'static str {
        TournamentError::code(self)
    }
}

impl Refusal for KnockoutDrawError {
    fn code(&self) -> &'static str {
        KnockoutDrawError::code(self)
    }
}

impl Refusal for SlugError {
    fn code(&self) -> &'static str {
        SlugError::code(*self)
    }
}

impl Refusal for WebsiteError {
    fn code(&self) -> &'static str {
        WebsiteError::code(*self)
    }
}

/// The code of `refusal`, so that one reading serves the value objects' refusals and the
/// tournament's alike.
#[expect(
    clippy::needless_pass_by_value,
    reason = "it is handed to `map_err`, which hands on the refusal by value"
)]
fn code_of(refusal: impl Refusal) -> String {
    refusal.code().to_owned()
}

/// The way a step moves something, as the feature writes it: up, and otherwise down, since the
/// steps' words allow no other.
fn direction_of(written: &str) -> Direction {
    if written == "up" {
        Direction::Up
    } else {
        Direction::Down
    }
}

/// The details of a tournament that is as `said` says, and otherwise well made: the Spring Open, in
/// the first sport and the first format its site offers, from 3 to 5 October 2026, in Victoria. A
/// tournament whose start is said and whose finish is not finishes when it starts, so that saying
/// one never makes the other wrong.
///
/// # Panics
///
/// Where the country `said` names is not one there is, or has no regions and `said` says nothing of
/// the region, or where a start or finish it says is not a moment a date can hold.
fn made_of(said: &Said) -> Result<Made, String> {
    let website = Website::from_str(said.website.as_deref().unwrap_or("croquetscores.com"))
        .map_err(code_of)?;
    let country = Countries::there_are()
        .find(said.country.as_deref().unwrap_or("au"))
        .expect("a country")
        .clone();
    let region = match &said.region {
        Maybe::Value(region) => Some(region.clone()),
        Maybe::Null => None,
        Maybe::Absent if country.code() == "au" => Some("vic".to_owned()),
        Maybe::Absent => Some(country.regions()[0].code().to_owned()),
    };
    let starts = said.starts.unwrap_or(SPRING_OPEN_STARTS);
    let finishes = said.finishes.unwrap_or(if said.starts.is_none() {
        SPRING_OPEN_FINISHES
    } else {
        starts
    });
    let default_sport = if website.site() == Site::GateballScores {
        "gb"
    } else {
        "ac"
    };
    Ok(Made {
        website,
        name: TournamentName::new(said.name.as_deref().unwrap_or("Spring Open"))
            .map_err(code_of)?,
        starts: ReadOnlyDate::from_millis(starts).expect("a moment"),
        finishes: ReadOnlyDate::from_millis(finishes).expect("a moment"),
        format: TournamentFormat::from_str(said.format.as_deref().unwrap_or("Standard"))
            .map_err(code_of)?,
        sport: Sport::from_str(said.sport.as_deref().unwrap_or(default_sport)).map_err(code_of)?,
        country,
        region,
        subtitle: match &said.subtitle {
            Maybe::Value(text) => TournamentSubtitle::new(text).map_err(code_of)?,
            Maybe::Null | Maybe::Absent => None,
        },
        level_tests_drawn: said.level_tests_drawn,
        national: said.national,
        international: said.international,
    })
}

/// What a scenario says a player is to be added as, or updated to, each as the feature writes it.
/// What it leaves unsaid is left out.
#[derive(Debug, Default, Clone)]
struct PlayerSaid {
    id: Option<String>,
    name: Option<String>,
    representing: Option<String>,
    flag: Option<String>,
    handicap: Option<String>,
    world_ranking_name: Option<String>,
    world_ranking_player_id: Option<String>,
}

/// What a scenario says a competition is to be added as, or updated to, each as the feature writes
/// it. What it leaves unsaid is left out. The rules are nothing until the scenario says one thing
/// of them, which is not the same as saying nothing of any: a losers knockout is played and counted
/// as the knockout it takes losers from unless it is said otherwise.
#[derive(Debug, Default, Clone)]
struct CompetitionSaid {
    id: Option<String>,
    name: Option<String>,
    best_of: Option<f64>,
    rounds: Option<f64>,
    tie_break: Option<String>,
    rules: Option<CompetitionRulesSaid>,
    draw_places: Option<f64>,
    draw_rounds: Vec<Option<f64>>,
    /// The kind a change of kind makes the competition: block, knockout or Swiss, as the feature
    /// writes it.
    kind: Option<String>,
}

/// What a scenario says a team is to be added as, or updated to, each as the feature writes it.
#[derive(Debug, Default, Clone)]
struct TeamSaid {
    id: Option<String>,
    name: Option<String>,
    short: Option<String>,
    flag: Option<String>,
}

/// What a scenario says a team player is to be added as: its id, where it says one.
#[derive(Debug, Default, Clone)]
struct TeamPlayerSaid {
    id: Option<String>,
}

/// What a scenario says a test is to be added as, or updated to, each as the feature writes it. A
/// team is given as the feature gives it, by its name or by its id. What is left unsaid is the
/// default a test added is given, or what the test already is when it is updated.
#[derive(Debug, Default, Clone)]
struct TestSaid {
    first: Option<String>,
    second: Option<String>,
    starts: Option<String>,
    finishes: Option<String>,
    expected_matches: Option<f64>,
    best_of: Option<f64>,
    /// `Absent` where the scenario says nothing of the group, and `Null` where it says the test is
    /// in no group.
    group: Maybe<String>,
}

/// What a scenario says of a tournament and of what it holds, the tournament it makes, and why what
/// it asks is refused.
#[derive(Debug, Default, World)]
struct Tournaments {
    // What the next competition added is to be, and what the next update of one says, and
    // what whatever asks says of the competitions: which have games, and which rounds of
    // which knockouts have been played.
    competition: CompetitionSaid,
    competition_update: CompetitionSaid,
    update_moves_a_player_with_games: bool,
    competitions_with_games: HashSet<String>,
    competitions_with_games_kept: HashSet<String>,
    rounds_with_decided_match: HashMap<String, Vec<u64>>,
    rounds_with_games: HashMap<String, Vec<u64>>,
    // What the next team added is to be, and what the next update of one says, and the team
    // players, what the next one added is to be and what the next update of one says, and which
    // have played games (`team/player`).
    team: TeamSaid,
    team_update: TeamSaid,
    // What the next test added is to be, and what the next update of one says, and what has been
    // played in each test, by the name the scenario gives it.
    test: TestSaid,
    test_update: TestSaid,
    tests_played: HashMap<String, TestPlayed>,
    team_player: TeamPlayerSaid,
    team_players_with_games: HashSet<String>,
    // What the next player added is to be, and what the next update of one says.
    player: PlayerSaid,
    player_update: PlayerSaid,
    /// The world ranking player the next world ranking name changed alone is to be tied to.
    change_ties_to: Option<String>,
    /// What the world ranking player the rankings rename was called before, and the ids of the
    /// players the rankings knew by name as them, as the rename is said to the tournament.
    renamed_was: String,
    known_by_name: Vec<String>,
    /// The players, by name, that whatever asks says have played games.
    players_with_games: HashSet<String>,
    /// The account the Background names, which created the tournament and so manages it.
    account: Option<AccountId>,
    /// Who asks, where the scenario says, which is the account of the Background otherwise.
    asker: Option<Asker>,
    moment: Option<ReadOnlyDate>,
    id: Option<TournamentId>,
    // What a tournament the scenario creates is to be created as, and what an update of it
    // says.
    creating: Said,
    updating: Said,
    // What the tournament the stream begins with was created as, and what happened to it
    // after.
    created: Option<Said>,
    brought_over_at: Option<String>,
    later: Vec<Event>,
    /// A stream the scenario made by hand, for what no tournament would have recorded.
    kept: Option<Vec<Event>>,
    taken: HashSet<String>,
    tournament: Option<Tournament>,
    /// What refused the last step that could be refused, where it was refused. A step that cannot
    /// be refused leaves it as it was, since no scenario asks whether one was.
    refusal: Option<String>,
}

impl Tournaments {
    /// The account the scenario named, which creates the tournament.
    ///
    /// # Panics
    ///
    /// Where no account has been named.
    fn creator(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    /// Who asks: whoever the scenario says, or else the account it named.
    ///
    /// # Panics
    ///
    /// Where nobody is said to ask and no account has been named.
    fn by(&self) -> Asker {
        self.asker
            .clone()
            .unwrap_or_else(|| Asker::Account(self.creator()))
    }

    /// The moment the scenario named, which everything is asked or happens at.
    ///
    /// # Panics
    ///
    /// Where no moment has been named.
    fn at(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    /// The id the scenario named, or else one minted now and kept, so that a tournament created
    /// and one rebuilt from its stream are the same tournament.
    fn id_or_new(&mut self) -> TournamentId {
        self.id.get_or_insert_with(TournamentId::mint).clone()
    }

    /// The tournament the scenario made.
    ///
    /// # Panics
    ///
    /// Where there is none, because the scenario made none or making it was refused.
    fn tournament(&self) -> &Tournament {
        self.tournament
            .as_ref()
            .unwrap_or_else(|| panic!("there is no tournament: {:?}", self.refusal))
    }

    fn taken(&self) -> impl Fn(&TournamentAddress) -> bool + '_ {
        |address| self.taken.contains(&address.to_string())
    }

    /// The creating of the tournament a stream begins with, as the stream says it was created, or
    /// brought over: made by the tournament itself, so that what the stream holds is only ever what
    /// a tournament could have recorded.
    ///
    /// # Panics
    ///
    /// Where no account or no moment has been named; where what the stream was created as cannot be
    /// made, as `made_of` says, or is refused; where the slug it was brought over at is not a slug;
    /// or where the domain panics on creating it, which `Tournament::create` and
    /// `Tournament::bring_over` say never happens in practice.
    fn creation(&mut self, said: &Said) -> Event {
        let made = made_of(said).expect("a tournament that can be made");
        let by = Asker::Account(self.creator());
        let (id, at) = (self.id_or_new(), self.at());
        let mut tournament = match &self.brought_over_at {
            None => Tournament::create(id, made.website, &made.details(), &|_| false, &by, at),
            Some(slug) => Tournament::bring_over(
                id,
                made.website,
                &made.details(),
                &Slug::from_str(slug).expect("a slug"),
                &by,
                at,
            ),
        }
        .expect("a tournament that can be created");
        tournament.hand_over().remove(0)
    }

    /// What the stream holds: the one the scenario made by hand, or else the creating of the
    /// tournament it began and what happened to it after.
    ///
    /// # Panics
    ///
    /// Where the scenario made no stream by hand and began none, or the tournament it began cannot
    /// be created, as `creation` says.
    fn stream(&mut self) -> Vec<Event> {
        if let Some(kept) = &self.kept {
            return kept.clone();
        }
        let said = self.created.clone().expect("no stream has been begun");
        let mut stream = vec![self.creation(&said)];
        stream.extend(self.later.clone());
        stream
    }

    /// The tournament rebuilt from the stream, or why it is refused.
    ///
    /// # Panics
    ///
    /// As `stream` does, or where the domain panics on rebuilding it, which
    /// `Tournament::from_stream` says never happens in practice.
    fn rebuilt(&mut self) -> Result<Tournament, String> {
        let (id, stream) = (self.id_or_new(), self.stream());
        Tournament::from_stream(id, &stream).map_err(code_of)
    }

    /// Keeps the tournament `made`, or the code of what refused it.
    ///
    /// What refused an earlier attempt is forgotten when this one succeeds, so that a step that
    /// asks whether the last attempt was refused is not answered by one before it.
    fn keep(&mut self, made: Result<Tournament, String>) {
        match made {
            Ok(tournament) => {
                self.tournament = Some(tournament);
                self.refusal = None;
            }
            Err(code) => self.refusal = Some(code),
        }
    }

    /// Kept in the stream the scenario made by hand where there is one, and after what the
    /// tournament was created as where there is not.
    fn push_kept(&mut self, event: Event) {
        match &mut self.kept {
            Some(kept) => kept.push(event),
            None => self.later.push(event),
        }
    }

    /// Who keeps what the scenario keeps by hand, and when: the account of the Background, at the
    /// scenario's moment.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account or no moment.
    fn kept_by(&self) -> (String, String) {
        (self.creator().to_string(), self.at().to_iso_string())
    }

    /// The competition called `name` in the tournament the scenario's stream makes, where
    /// `competition_named` is the competition of a tournament in hand.
    ///
    /// # Panics
    ///
    /// Where the stream does not make a tournament, as `stream` and `rebuilt` say, or the
    /// tournament it makes has no competition called `name`.
    fn competition_of(&mut self, name: &str) -> CompetitionInTournament {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        competition_named(&tournament, name)
    }

    /// That `happening` happened to the tournament after everything the stream holds already: done
    /// to the tournament the stream leaves, so that it records what a tournament would have.
    ///
    /// # Panics
    ///
    /// Where the stream does not make a tournament, as `stream` says or by being refused; where
    /// nobody is said to ask and no account has been named, or no moment has been named; or where
    /// `happening` is refused.
    fn happened(
        &mut self,
        happening: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), String>,
    ) {
        let mut tournament = self.rebuilt().expect("a stream that makes a tournament");
        let (by, at) = (self.by(), self.at());
        happening(&mut tournament, &by, at).expect("something that can happen");
        // After a stream the scenario made by hand, what happens is kept in that stream.
        match &mut self.kept {
            Some(kept) => kept.extend(tournament.hand_over()),
            None => self.later.extend(tournament.hand_over()),
        }
    }

    // Asking the tournament something may be refused, and the scenario says whether it
    // expects that, so a refusal is kept rather than raised, and forgotten when a later asking
    // succeeds.
    /// Asks the tournament the scenario made what `asking` asks, keeping any refusal.
    ///
    /// # Panics
    ///
    /// Where nobody is said to ask and no account has been named, no moment has been named, or the
    /// scenario has no tournament.
    fn ask(
        &mut self,
        asking: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), String>,
    ) {
        let (by, at) = (self.by(), self.at());
        let tournament = self.tournament.as_mut().expect("there is no tournament");
        self.refusal = asking(tournament, &by, at).err();
    }

    /// What the scenario says the tournament is, as one created is said. One whose start is unsaid
    /// starts at the scenario's moment: a tournament is brought over as created when it started,
    /// years ago, and one starting in the year the steps otherwise give would be refused as
    /// starting after next year.
    fn said_of_bringing_over(&self) -> Said {
        Said {
            starts: self
                .creating
                .starts
                .or(self.moment.map(ReadOnlyDate::to_millis)),
            ..self.creating.clone()
        }
    }

    fn created_as(&mut self, said: Said) {
        self.created = Some(said);
    }

    /// What `tournament` is, said again with what the update changes. What an update says of level
    /// tests is what the tournament was created saying of them, and left unsaid when it was created
    /// without saying, so that it is decided again by the update as it was by creating it.
    ///
    /// # Panics
    ///
    /// Where a start or finish `changed` says is not a moment a date can hold.
    fn update_of(&self, tournament: &Tournament, changed: &Said) -> Result<Made, String> {
        let said_level_tests = self
            .created
            .as_ref()
            .and_then(|said| said.level_tests_drawn);
        let region = match &changed.region {
            Maybe::Absent => tournament
                .region()
                .map_or(Maybe::Null, |region| Maybe::Value(region.code().to_owned())),
            said => said.clone(),
        };
        let said = Said {
            website: Some(tournament.website().host().to_owned()),
            name: Some(
                changed
                    .name
                    .clone()
                    .unwrap_or_else(|| tournament.name().to_string()),
            ),
            starts: Some(
                changed
                    .starts
                    .unwrap_or_else(|| tournament.starts().to_millis()),
            ),
            finishes: Some(
                changed
                    .finishes
                    .unwrap_or_else(|| tournament.finishes().to_millis()),
            ),
            format: Some(
                changed
                    .format
                    .clone()
                    .unwrap_or_else(|| tournament.format().name().to_owned()),
            ),
            sport: Some(
                changed
                    .sport
                    .clone()
                    .unwrap_or_else(|| tournament.sport().code().to_owned()),
            ),
            country: Some(tournament.country().code().to_owned()),
            region,
            subtitle: match &changed.subtitle {
                Maybe::Absent => tournament.subtitle().map_or(Maybe::Null, |subtitle| {
                    Maybe::Value(subtitle.markdown().to_owned())
                }),
                said => said.clone(),
            },
            level_tests_drawn: match changed.level_tests_drawn {
                Some(said) => Some(said),
                None => said_level_tests.map(|_| tournament.level_tests_drawn()),
            },
            national: Some(tournament.national()),
            international: Some(
                changed
                    .international
                    .unwrap_or_else(|| tournament.international()),
            ),
        };
        made_of(&said)
    }
}

// Shared by more than one family of steps in `support/` -------------------------------------

/// Where `ordinal` comes in the order, counting from nought.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
fn position_of(ordinal: &str) -> usize {
    ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == ordinal)
        .unwrap_or_else(|| panic!("no such ordinal as {ordinal}"))
}

/// The competition in `tournament` called `name`.
///
/// # Panics
///
/// Where `tournament` has no competition called `name`.
fn competition_named(tournament: &Tournament, name: &str) -> CompetitionInTournament {
    tournament
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.name().as_str() == name)
        .unwrap_or_else(|| panic!("the tournament has no competition {name}"))
        .clone()
}

/// `written` read as a competition id.
///
/// # Panics
///
/// Where `written` is not a competition id.
fn competition_id(written: &str) -> CompetitionId {
    CompetitionId::from_str(written).expect("a competition id")
}

fn best_of_of(games: f64) -> Result<BestOf, String> {
    BestOf::new(games).map_err(code_of)
}

/// What has been played in the test named `name`, as the scenario says it: its matches started and
/// the most games any two players have played, and whether it has a game in use at all.
fn played_of(world: &Tournaments, name: &str) -> TestPlayed {
    let mut played = world.tests_played.get(name).copied().unwrap_or_default();
    played.has_games |= world.competitions_with_games_kept.contains(name);
    played
}

/// The team of `tournament` called `name`, if it has one.
fn team_called<'a>(tournament: &'a Tournament, name: &str) -> Option<&'a Team> {
    tournament
        .teams()
        .into_iter()
        .find(|team| team.name().to_string() == name)
}

/// The player of `team` called `name`, if it has one.
fn team_player_called<'a>(team: &'a Team, name: &str) -> Option<&'a TeamPlayer> {
    team.players()
        .into_iter()
        .find(|player| player.name().to_string() == name)
}

/// The player of `team` called `name`.
///
/// # Panics
///
/// Where `team` has no player called `name`.
fn team_player_named(team: &Team, name: &str) -> TeamPlayer {
    team_player_called(team, name)
        .cloned()
        .unwrap_or_else(|| panic!("the team has no player {name}"))
}

/// The team that has a player of this name, for what is said of a player without the team.
///
/// # Panics
///
/// Where no team of `tournament` has a player called `name`.
fn team_having(tournament: &Tournament, name: &str) -> Team {
    tournament
        .teams()
        .into_iter()
        .find(|team| team_player_called(team, name).is_some())
        .cloned()
        .unwrap_or_else(|| panic!("no team has a player {name}"))
}

/// The team a name is for and its id, or a new id where there is none, so that what is asked of a
/// team the tournament does not have is refused as it would be, not failed to be asked at all.
fn team_or_new(tournament: &Tournament, name: &str) -> (TeamId, Option<Team>) {
    match team_called(tournament, name).cloned() {
        Some(team) => (team.id().clone(), Some(team)),
        None => (TeamId::mint(), None),
    }
}

/// The team a written reference is: its id where it is one, or else the team of that name.
fn team_ref_of(tournament: &Tournament, written: &str) -> TeamId {
    TeamId::from_str(written).unwrap_or_else(|_| team_or_new(tournament, written).0)
}

/// What the runner carries out of these steps: the aggregate's features, as
/// `aggregate_features` chooses them among those of its folder.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::aggregate::<Tournaments>(
        "specs/domain/tournaments/tournament",
        |path| aggregate_features::is_the_aggregates(path, file!()),
    )
}
