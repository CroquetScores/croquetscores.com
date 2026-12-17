//! The steps of the tournament's features, carried out against
//! `src/crates/domain/src/tournaments/tournament.rs`. Not a harness of cargo's: cucumber reads the
//! features and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The world, what more than one family of steps uses, and the steps of the tournament itself are
//! here; the steps of its players, competitions, teams and tests are in the modules under
//! `support/`, since one file of 7,000 lines was too long to read.
#[path = "../../support/aggregate_features.rs"]
mod aggregate_features;
#[path = "support/competitions.rs"]
mod competitions;
#[path = "support/players.rs"]
mod players;
#[path = "support/teams.rs"]
mod teams;
#[path = "support/tests.rs"]
mod tests;
#[path = "support/world_ranking_renames.rs"]
mod world_ranking_renames;

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{Event, Maybe, TournamentArchived};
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
use croquetscores_domain::tournaments::value_objects::region::Region;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_name::TournamentName;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use croquetscores_domain::tournaments::value_objects::website::{Site, Website, WebsiteError};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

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

// The stream ----------------------------------------------------------------

/// Names the account `written`, which creates the tournament and so manages it.
///
/// # Panics
///
/// Where `written` is not an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Tournaments, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

/// Names the moment everything is asked or happens at.
///
/// # Panics
///
/// Where `count` is not a moment a date can hold.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Tournaments, count: i64) {
    world.moment = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

/// Names the id the tournament is to have.
///
/// # Panics
///
/// Where `written` is not a tournament id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tournament id {string}")]
fn the_tournament_id(world: &mut Tournaments, written: String) {
    world.id = Some(TournamentId::from_str(&written).expect("a tournament id"));
}

/// Has the account `written` ask, rather than the account the scenario named.
///
/// # Panics
///
/// Where `written` is not an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Tournaments, written: String) {
    world.asker = Some(Asker::Account(
        AccountId::from_str(&written).expect("an account"),
    ));
}

/// Has whoever asks ask as an administrator of the site.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named.
#[given("that account administers the site")]
fn that_account_administers_the_site(world: &mut Tournaments) {
    let account = world.by().account().clone();
    world.asker = Some(Asker::Administrator(account));
}

#[given(expr = "the address {string} is taken")]
fn the_address_is_taken(world: &mut Tournaments, address: String) {
    world.taken.insert(address);
}

/// Takes every address from `first` to `last`.
///
/// # Panics
///
/// Where either address is shorter than two characters or does not end in two digits, or the two
/// differ before those digits.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "every address from {string} to {string} is taken")]
fn every_address_from_is_taken(world: &mut Tournaments, first: String, last: String) {
    // The addresses are one and the same but for the two digits that end them.
    let (stem, from) = first.split_at(first.len() - 2);
    let (last_stem, to) = last.split_at(last.len() - 2);
    assert_eq!(stem, last_stem);
    let (from, to): (u32, u32) = (from.parse().expect("digits"), to.parse().expect("digits"));
    world
        .taken
        .extend((from..=to).map(|number| format!("{stem}{number:02}")));
}

// What the tournament a scenario creates is to be created as -----------------

#[given(expr = "the website {string}")]
fn the_website(world: &mut Tournaments, host: String) {
    world.creating.website = Some(host);
}

#[given(expr = "the tournament name {string}")]
fn the_tournament_name(world: &mut Tournaments, name: String) {
    world.creating.name = Some(name);
}

#[given(expr = "the tournament is to start at {int} milliseconds after the start of 1970")]
fn the_tournament_is_to_start_at(world: &mut Tournaments, count: i64) {
    world.creating.starts = Some(count);
}

#[given(expr = "the tournament is to finish at {int} milliseconds after the start of 1970")]
fn the_tournament_is_to_finish_at(world: &mut Tournaments, count: i64) {
    world.creating.finishes = Some(count);
}

#[given(expr = "the format {string}")]
fn the_format(world: &mut Tournaments, format: String) {
    world.creating.format = Some(format);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Tournaments, sport: String) {
    world.creating.sport = Some(sport);
}

#[given(expr = "the country {string}")]
fn the_country(world: &mut Tournaments, country: String) {
    world.creating.country = Some(country);
}

#[given(expr = "the region {string}")]
fn the_region(world: &mut Tournaments, region: String) {
    world.creating.region = Maybe::Value(region);
}

#[given("no region")]
fn no_region(world: &mut Tournaments) {
    world.creating.region = Maybe::Null;
}

#[given(expr = "the subtitle {string}")]
fn the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.creating.subtitle = Maybe::Value(subtitle);
}

#[given("no subtitle")]
fn no_subtitle(world: &mut Tournaments) {
    world.creating.subtitle = Maybe::Null;
}

/// Checks that the scenario has said nothing of level tests.
///
/// # Panics
///
/// Where it has said whether the tournament draws a level test.
#[given("nothing is said of level tests")]
fn nothing_is_said_of_level_tests(world: &mut Tournaments) {
    assert!(world.creating.level_tests_drawn.is_none());
}

#[given("the tournament is said to draw a level test")]
fn the_tournament_is_said_to_draw_a_level_test(world: &mut Tournaments) {
    world.creating.level_tests_drawn = Some(true);
}

#[given("the tournament is said not to draw a level test")]
fn the_tournament_is_said_not_to_draw_a_level_test(world: &mut Tournaments) {
    world.creating.level_tests_drawn = Some(false);
}

/// Checks that the scenario has said nothing of whether the tournament is national.
///
/// # Panics
///
/// Where it has said that it is.
#[given("nothing is said of whether the tournament is national")]
fn nothing_is_said_of_whether_national(world: &mut Tournaments) {
    assert!(world.creating.national.is_none());
}

/// Checks that the scenario has said nothing of whether the tournament is international.
///
/// # Panics
///
/// Where it has said that it is.
#[given("nothing is said of whether the tournament is international")]
fn nothing_is_said_of_whether_international(world: &mut Tournaments) {
    assert!(world.creating.international.is_none());
}

#[given("the tournament is said to be national")]
fn the_tournament_is_said_to_be_national(world: &mut Tournaments) {
    world.creating.national = Some(true);
}

#[given("the tournament is said to be international")]
fn the_tournament_is_said_to_be_international(world: &mut Tournaments) {
    world.creating.international = Some(true);
}

// The stream a scenario begins with --------------------------------------------

#[given(expr = "a stream where a tournament was created as {string}")]
fn a_stream_where_a_tournament_was_created_as(world: &mut Tournaments, name: String) {
    world.created_as(Said {
        name: Some(name),
        ..Said::default()
    });
}

/// Created in the year and the sport an address says, and named so that its name makes its slug:
/// the Spring Open is found at "spring-open".
///
/// # Panics
///
/// Where `written` is not a tournament address; where the tournament cannot be created, as
/// `creation` says; or where, once created, it is not found at `written`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where a tournament was created at {string}")]
fn a_stream_where_a_tournament_was_created_at(world: &mut Tournaments, written: String) {
    let address = TournamentAddress::from_str(&written).expect("an address");
    let year = i64::from(address.year());
    let moment = |day: &str| {
        ReadOnlyDate::from_str(&format!("{year}-{day}T00:00:00.000Z"))
            .expect("a moment")
            .to_millis()
    };
    world.created_as(Said {
        sport: Some(address.sport().code().to_owned()),
        starts: Some(moment("10-03")),
        finishes: Some(moment("10-05")),
        ..Said::default()
    });
    assert_eq!(
        world.rebuilt().expect("a tournament").address().to_string(),
        written,
        "a tournament created as the Spring Open is not found there"
    );
}

#[given(expr = "a stream where a tournament was created on the website {string}")]
fn a_stream_where_a_tournament_was_created_on(world: &mut Tournaments, website: String) {
    world.created_as(Said {
        website: Some(website),
        ..Said::default()
    });
}

#[given(
    expr = "a stream where a tournament was created starting at {int} milliseconds after the start of 1970"
)]
fn a_stream_where_a_tournament_was_created_starting(world: &mut Tournaments, count: i64) {
    world.created_as(Said {
        starts: Some(count),
        ..Said::default()
    });
}

#[given(
    expr = "a stream where a tournament was created finishing at {int} milliseconds after the start of 1970"
)]
fn a_stream_where_a_tournament_was_created_finishing(world: &mut Tournaments, count: i64) {
    world.created_as(Said {
        finishes: Some(count),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the format {string}")]
fn a_stream_where_a_tournament_was_created_in_the_format(world: &mut Tournaments, format: String) {
    world.created_as(Said {
        format: Some(format),
        ..Said::default()
    });
}

#[given(
    regex = r#"^a stream where a tournament was created in the format "([^"]*)" and the sport "([^"]*)"$"#
)]
fn a_stream_where_a_tournament_was_created_in_the_format_and_the_sport(
    world: &mut Tournaments,
    format: String,
    sport: String,
) {
    world.created_as(Said {
        format: Some(format),
        sport: Some(sport),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the country {string}")]
fn a_stream_where_a_tournament_was_created_in_the_country(
    world: &mut Tournaments,
    country: String,
) {
    world.created_as(Said {
        country: Some(country),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the sport {string}")]
fn a_stream_where_a_tournament_was_created_in_the_sport(world: &mut Tournaments, sport: String) {
    world.created_as(Said {
        sport: Some(sport),
        ..Said::default()
    });
}

/// Said of the tournament the stream begins with, after the step that begins it.
///
/// # Panics
///
/// Where no stream has been begun.
fn created_also(world: &mut Tournaments, also: impl FnOnce(&mut Said)) {
    also(world.created.as_mut().expect("no stream has been begun"));
}

/// Says the stream's tournament was created in the region `region`.
///
/// # Panics
///
/// Where no stream has been begun.
#[given(expr = "it was created in the region {string}")]
fn it_was_created_in_the_region(world: &mut Tournaments, region: String) {
    created_also(world, |said| said.region = Maybe::Value(region));
}

/// Says the stream's tournament was created in no region.
///
/// # Panics
///
/// Where no stream has been begun.
#[given("it was created in no region")]
fn it_was_created_in_no_region(world: &mut Tournaments) {
    created_also(world, |said| said.region = Maybe::Null);
}

/// Says the stream's tournament was created drawing a level test.
///
/// # Panics
///
/// Where no stream has been begun.
#[given("it was created drawing a level test")]
fn it_was_created_drawing_a_level_test(world: &mut Tournaments) {
    created_also(world, |said| said.level_tests_drawn = Some(true));
}

#[given("a stream where a tournament was created with no subtitle")]
fn a_stream_where_a_tournament_was_created_with_no_subtitle(world: &mut Tournaments) {
    world.created_as(Said {
        subtitle: Maybe::Null,
        ..Said::default()
    });
}

#[given("a stream where a tournament was created as a national event")]
fn a_stream_where_a_tournament_was_created_as_a_national_event(world: &mut Tournaments) {
    world.created_as(Said {
        national: Some(true),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was brought over at the slug {string}")]
fn a_stream_where_a_tournament_was_brought_over(world: &mut Tournaments, slug: String) {
    world.brought_over_at = Some(slug);
    let said = world.said_of_bringing_over();
    world.created_as(said);
}

/// A stream that does not begin by creating the tournament, so is not a tournament's.
///
/// # Panics
///
/// Where no account or no moment has been named.
#[given("a stream that begins with a tournament being archived")]
fn a_stream_that_begins_with_a_tournament_being_archived(world: &mut Tournaments) {
    world.kept = Some(vec![Event::TournamentArchived(TournamentArchived {
        created_by: world.creator().to_string(),
        occurred_at: world.at().to_iso_string(),
    })]);
}

#[given("a stream with nothing kept in it")]
fn a_stream_with_nothing_kept_in_it(world: &mut Tournaments) {
    world.kept = Some(Vec::new());
}

// What happened to the tournament after everything its stream holds already ---------

/// Says the stream's tournament was archived.
///
/// # Panics
///
/// Where archiving it is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::archive` says never happens in practice.
#[given("it was archived")]
fn it_was_archived(world: &mut Tournaments) {
    world.happened(|tournament, by, at| tournament.archive(by, at).map_err(code_of));
}

/// Says the stream's tournament was restored.
///
/// # Panics
///
/// Where restoring it is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::restore` says never happens in practice.
#[given("it was restored")]
fn it_was_restored(world: &mut Tournaments) {
    world.happened(|tournament, by, at| tournament.restore(by, at).map_err(code_of));
}

/// Says the account `written` was made a manager of the stream's tournament.
///
/// # Panics
///
/// Where `written` is not an account id, or making it a manager is refused, or as `happened` does;
/// or the domain panics on it, which `Tournament::add_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was made a manager of it")]
fn the_account_was_made_a_manager_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| tournament.add_manager(&account, by, at).map_err(code_of));
}

/// Says the account `written` was taken off the stream's tournament's managers.
///
/// # Panics
///
/// Where `written` is not an account id, or taking it off is refused, or as `happened` does; or the
/// domain panics on it, which `Tournament::remove_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was taken off its managers")]
fn the_account_was_taken_off_its_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament.remove_manager(&account, by, at).map_err(code_of)
    });
}

/// Says the account `written` was made a scorer of the stream's tournament.
///
/// # Panics
///
/// Where `written` is not an account id, or making it a scorer is refused, or as `happened` does;
/// or the domain panics on it, which `Tournament::add_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was made a scorer of it")]
fn the_account_was_made_a_scorer_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| tournament.add_scorer(&account, by, at).map_err(code_of));
}

/// Says the account `written` was taken off the stream's tournament's scorers.
///
/// # Panics
///
/// Where `written` is not an account id, or taking it off is refused, or as `happened` does; or the
/// domain panics on it, which `Tournament::remove_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was taken off its scorers")]
fn the_account_was_taken_off_its_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world
        .happened(|tournament, by, at| tournament.remove_scorer(&account, by, at).map_err(code_of));
}

/// Updated, with only what the step says changed, as it would be updated by asking.
///
/// # Panics
///
/// Where the stream does not make a tournament, as `stream` says or by being refused; where what
/// the update says cannot be made, as `update_of` says; where the update is refused, or as
/// `happened` says otherwise; or the domain panics on it, which `Tournament::update` says never
/// happens in practice.
fn updated_with(world: &mut Tournaments, changed: &Said) {
    let taken = world.taken.clone();
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let made = world.update_of(&tournament, changed).expect("details");
    world.happened(|tournament, by, at| {
        tournament
            .update(
                &made.details(),
                &|address| taken.contains(&address.to_string()),
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Says the stream's tournament was updated to be called `name`.
///
/// # Panics
///
/// Where the update is refused, or as `updated_with` does.
#[given(expr = "it was updated with the name {string}")]
fn it_was_updated_with_the_name(world: &mut Tournaments, name: String) {
    updated_with(
        world,
        &Said {
            name: Some(name),
            ..Said::default()
        },
    );
}

/// Says the stream's tournament was updated to be played in the sport `sport`.
///
/// # Panics
///
/// Where the sport is refused, or as `updated_with` does.
#[given(expr = "it was updated with the sport {string}")]
fn it_was_updated_with_the_sport(world: &mut Tournaments, sport: String) {
    updated_with(
        world,
        &Said {
            sport: Some(sport),
            ..Said::default()
        },
    );
}

/// What was kept, written over after the fact, so that a stream is one the site would have
/// refused to keep. Said of the last thing kept, which is what the scenario has just made.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or nothing has been kept in it, or the last thing
/// kept has no `thing` that the step can write over.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the last thing kept has the {word} {string}")]
fn the_last_thing_kept_has(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    match (last, thing.as_str()) {
        (Event::TournamentCreated(event), "website") => event.website = kept,
        (Event::TournamentCreated(event), "creator") => event.created_by = kept,
        (Event::TournamentCreated(event), "name") => event.name = kept,
        (Event::TournamentUpdated(event), "name") => event.name = kept,
        (Event::TournamentCreated(event), "starts") => event.starts = kept,
        (Event::TournamentUpdated(event), "starts") => event.starts = kept,
        (Event::TournamentCreated(event), "finishes") => event.finishes = kept,
        (Event::TournamentUpdated(event), "finishes") => event.finishes = kept,
        (Event::TournamentCreated(event), "format") => event.format = kept,
        (Event::TournamentUpdated(event), "format") => event.format = kept,
        (Event::TournamentCreated(event), "sport") => event.sport = kept,
        (Event::TournamentUpdated(event), "sport") => event.sport = kept,
        (Event::TournamentCreated(event), "country") => event.country = kept,
        (Event::TournamentUpdated(event), "country") => event.country = kept,
        (Event::TournamentCreated(event), "region") => event.region = Some(kept),
        (Event::TournamentUpdated(event), "region") => event.region = Some(kept),
        (Event::TournamentCreated(event), "address") => event.address = kept,
        (Event::TournamentUpdated(event), "address") => event.address = kept,
        (Event::TournamentCreated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentArchived(event), "moment") => event.occurred_at = kept,
        (Event::TournamentRestored(event), "moment") => event.occurred_at = kept,
        (Event::ManagerAdded(event), "moment") => event.occurred_at = kept,
        (Event::ManagerRemoved(event), "moment") => event.occurred_at = kept,
        (Event::ScorerAdded(event), "moment") => event.occurred_at = kept,
        (Event::ScorerRemoved(event), "moment") => event.occurred_at = kept,
        (Event::ManagerAdded(event), "account") => event.account = kept,
        (Event::ScorerAdded(event), "account") => event.account = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// A tournament kept before whether it draws a level test was kept at all.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or it does not begin with a tournament being
/// created.
#[given("the creation was kept without whether a level test is drawn")]
fn the_creation_was_kept_without_whether_a_level_test_is_drawn(world: &mut Tournaments) {
    let mut stream = world.stream();
    match stream.first_mut() {
        Some(Event::TournamentCreated(event)) => event.level_tests_drawn = None,
        other => panic!("not a tournament being created: {other:?}"),
    }
    world.kept = Some(stream);
}

/// Rebuilds the tournament from the stream, keeping why where that is refused.
///
/// # Panics
///
/// As `rebuilt` does.
#[given("the tournament is rebuilt from the stream")]
#[when("the tournament is rebuilt from the stream")]
fn the_tournament_is_rebuilt_from_the_stream(world: &mut Tournaments) {
    let made = world.rebuilt();
    world.keep(made);
}

// What the update says --------------------------------------------------------

#[given(expr = "the update calls it {string}")]
fn the_update_calls_it(world: &mut Tournaments, name: String) {
    world.updating.name = Some(name);
}

#[given(expr = "the update starts it at {int} milliseconds after the start of 1970")]
fn the_update_starts_it_at(world: &mut Tournaments, count: i64) {
    world.updating.starts = Some(count);
}

#[given(expr = "the update finishes it at {int} milliseconds after the start of 1970")]
fn the_update_finishes_it_at(world: &mut Tournaments, count: i64) {
    world.updating.finishes = Some(count);
}

#[given(expr = "the update plays it in the format {string}")]
fn the_update_plays_it_in_the_format(world: &mut Tournaments, format: String) {
    world.updating.format = Some(format);
}

#[given(expr = "the update plays it in the sport {string}")]
fn the_update_plays_it_in_the_sport(world: &mut Tournaments, sport: String) {
    world.updating.sport = Some(sport);
}

#[given(expr = "the update puts it in the region {string}")]
fn the_update_puts_it_in_the_region(world: &mut Tournaments, region: String) {
    world.updating.region = Maybe::Value(region);
}

#[given("the update puts it in no region")]
fn the_update_puts_it_in_no_region(world: &mut Tournaments) {
    world.updating.region = Maybe::Null;
}

#[given(expr = "the update gives it the subtitle {string}")]
fn the_update_gives_it_the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.updating.subtitle = Maybe::Value(subtitle);
}

#[given("the update draws a level test")]
fn the_update_draws_a_level_test(world: &mut Tournaments) {
    world.updating.level_tests_drawn = Some(true);
}

#[given("the update makes it an international event")]
fn the_update_makes_it_an_international_event(world: &mut Tournaments) {
    world.updating.international = Some(true);
}

// What it is asked ------------------------------------------------------------

/// Creates the tournament as the scenario says, keeping why where that is refused.
///
/// # Panics
///
/// Where no account or no moment has been named; where the scenario says a country there is not, or
/// one with no regions and nothing of the region, or a start or finish that is not a moment a date
/// can hold, as `made_of` says; or the domain panics on it, which `Tournament::create` says never
/// happens in practice.
#[when("a tournament is created")]
fn a_tournament_is_created(world: &mut Tournaments) {
    let made = made_of(&world.creating);
    let (id, by, at) = (
        world.id_or_new(),
        Asker::Account(world.creator()),
        world.at(),
    );
    let made = made.and_then(|made| {
        let taken = world.taken();
        Tournament::create(id, made.website, &made.details(), &taken, &by, at).map_err(code_of)
    });
    world.keep(made);
}

/// Brings the tournament over at the slug `slug` as the scenario says, keeping why where that is
/// refused.
///
/// # Panics
///
/// Where no account or no moment has been named; where the scenario says a country there is not, or
/// one with no regions and nothing of the region, or a start or finish that is not a moment a date
/// can hold, as `made_of` says; or the domain panics on it, which `Tournament::bring_over` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a tournament is brought over at the slug {string}")]
fn a_tournament_is_brought_over_at_the_slug(world: &mut Tournaments, slug: String) {
    let made = made_of(&world.said_of_bringing_over());
    let (id, by, at) = (
        world.id_or_new(),
        Asker::Account(world.creator()),
        world.at(),
    );
    let made = made.and_then(|made| {
        let slug = Slug::from_str(&slug).map_err(code_of)?;
        Tournament::bring_over(id, made.website, &made.details(), &slug, &by, at).map_err(code_of)
    });
    world.keep(made);
}

/// Asks the tournament to be updated as the update says.
///
/// # Panics
///
/// Where the update says a start or finish that is not a moment a date can hold, or the scenario
/// has no tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics
/// on it, which `Tournament::update` says never happens in practice.
#[when("the tournament is updated")]
fn the_tournament_is_updated(world: &mut Tournaments) {
    let changed = world.updating.clone();
    let taken = world.taken.clone();
    let made = world.update_of(world.tournament(), &changed);
    world.ask(|tournament, by, at| {
        let made = made?;
        tournament
            .update(
                &made.details(),
                &|address| taken.contains(&address.to_string()),
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Asks the tournament to be archived.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::archive` says never happens in practice.
#[when("somebody archives the tournament")]
fn somebody_archives_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, by, at| tournament.archive(by, at).map_err(code_of));
}

/// Asks the tournament to be restored.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::restore` says never happens in practice.
#[when("the tournament is restored")]
fn the_tournament_is_restored(world: &mut Tournaments) {
    world.ask(|tournament, by, at| tournament.restore(by, at).map_err(code_of));
}

/// Asks the tournament to make the account `written` a manager.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::add_manager`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is made a manager")]
fn the_account_is_made_a_manager(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.add_manager(&account, by, at).map_err(code_of));
}

/// Asks the tournament to take the account `written` off its managers.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::remove_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is taken off the managers")]
fn the_account_is_taken_off_the_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.remove_manager(&account, by, at).map_err(code_of));
}

/// Asks the tournament to make the account `written` a scorer.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::add_scorer`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is made a scorer")]
fn the_account_is_made_a_scorer(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.add_scorer(&account, by, at).map_err(code_of));
}

/// Asks the tournament to take the account `written` off its scorers.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::remove_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is taken off the scorers")]
fn the_account_is_taken_off_the_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.remove_scorer(&account, by, at).map_err(code_of));
}

/// Asks the tournament whether its manager notes may be written by whoever asks.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says.
#[when("the tournament's manager notes are written")]
fn the_tournaments_manager_notes_are_written(world: &mut Tournaments) {
    world.ask(|tournament, by, _| tournament.allow_writing_manager_notes(by).map_err(code_of));
}

/// Asks the tournament whether commentary may be written on it.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says.
#[when("commentary is written on the tournament")]
fn commentary_is_written_on_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, _, _| tournament.allow_writing_commentary().map_err(code_of));
}

// What it recorded, and what it is ---------------------------------------------

/// Checks that the tournament has recorded `count` events.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has recorded another number.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().recorded().len(), count);
}

/// Checks that the first thing the tournament recorded is as `is` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
fn first_recorded_is(world: &Tournaments, is: impl FnOnce(&Event) -> bool) {
    let recorded = world.tournament().recorded();
    assert!(recorded.first().is_some_and(is), "{recorded:?}");
}

/// Checks that the first thing the tournament recorded is its creation.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its creation")]
fn the_first_thing_it_recorded_is_its_creation(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentCreated(_)));
}

/// Checks that the first thing the tournament recorded is its update.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its update")]
fn the_first_thing_it_recorded_is_its_update(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentUpdated(_)));
}

/// Checks that the first thing the tournament recorded is its archiving.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its archiving")]
fn the_first_thing_it_recorded_is_its_archiving(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentArchived(_)));
}

/// Checks that the first thing the tournament recorded is its restoring.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its restoring")]
fn the_first_thing_it_recorded_is_its_restoring(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentRestored(_)));
}

/// Checks that the first thing the tournament recorded is an account being made a manager.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a manager being made")]
fn the_first_thing_it_recorded_is_a_manager_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerAdded(_)));
}

/// Checks that the first thing the tournament recorded is an account being taken off its managers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a manager being taken off")]
fn the_first_thing_it_recorded_is_a_manager_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerRemoved(_)));
}

/// Checks that the first thing the tournament recorded is an account being made a scorer.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a scorer being made")]
fn the_first_thing_it_recorded_is_a_scorer_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerAdded(_)));
}

/// Checks that the first thing the tournament recorded is an account being taken off its scorers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a scorer being taken off")]
fn the_first_thing_it_recorded_is_a_scorer_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerRemoved(_)));
}

/// Checks that everything the tournament recorded was caused by the account `account`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something caused by another
/// account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Tournaments, account: String) {
    let recorded = world.tournament().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    assert!(
        recorded
            .iter()
            .all(|event| event.created_by() == Some(account.as_str())),
        "{recorded:?}"
    );
}

/// Checks that nothing the tournament recorded holds `words`, either as JSON, which is how an event
/// is kept, or as a log shows it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something it recorded contains
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded does not contain {string}")]
fn what_it_recorded_does_not_contain(world: &mut Tournaments, words: String) {
    let recorded = world.tournament().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        for written in [event.data().to_string(), format!("{event:?}")] {
            assert!(!written.contains(&words), "it recorded {written}");
        }
    }
}

/// Checks that the tournament is known by the id `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is known by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is known by {string}")]
fn it_is_known_by(world: &mut Tournaments, id: String) {
    assert_eq!(world.tournament().id().value(), id);
}

/// Checks that the tournament is on the website `host`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is on another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is on the website {string}")]
fn the_tournament_is_on_the_website(world: &mut Tournaments, host: String) {
    assert_eq!(world.tournament().website().host(), host);
}

/// Checks that the tournament is called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is called otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is called {string}")]
fn the_tournament_is_called(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().name().as_str(), name);
}

/// Checks that the tournament starts at `moment`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it starts at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament starts at {string}")]
fn the_tournament_starts_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().starts().to_iso_string(), moment);
}

/// Checks that the tournament finishes at `moment`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it finishes at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament finishes at {string}")]
fn the_tournament_finishes_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().finishes().to_iso_string(), moment);
}

/// Checks that the tournament is played in the format `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the format {string}")]
fn the_tournament_is_played_in_the_format(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().format().name(), name);
}

/// Checks that the tournament is played in the sport `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the sport {string}")]
fn the_tournament_is_played_in_the_sport(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().sport().code(), code);
}

/// Checks that the tournament is played in the country `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the country {string}")]
fn the_tournament_is_played_in_the_country(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().country().code(), code);
}

/// Checks that the tournament is played in the region `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another, or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the region {string}")]
fn the_tournament_is_played_in_the_region(world: &mut Tournaments, code: String) {
    assert_eq!(
        world.tournament().region().map(Region::code),
        Some(code.as_str())
    );
}

/// Checks that the tournament is played in no region.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in one.
#[then("the tournament is played in no region")]
fn the_tournament_is_played_in_no_region(world: &mut Tournaments) {
    assert!(world.tournament().region().is_none());
}

/// Checks that the tournament's subtitle is `subtitle`.
///
/// # Panics
///
/// Where the scenario has no tournament, or its subtitle is another, or it has none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's subtitle is {string}")]
fn the_tournaments_subtitle_is(world: &mut Tournaments, subtitle: String) {
    assert_eq!(
        world
            .tournament()
            .subtitle()
            .map(TournamentSubtitle::markdown),
        Some(subtitle.as_str())
    );
}

/// Checks that the tournament has no subtitle.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[then("the tournament has no subtitle")]
fn the_tournament_has_no_subtitle(world: &mut Tournaments) {
    assert!(world.tournament().subtitle().is_none());
}

/// Checks that the tournament draws a level test.
///
/// # Panics
///
/// Where the scenario has no tournament, or it decides one on net games and hoops.
#[then("the tournament draws a level test")]
fn the_tournament_draws_a_level_test(world: &mut Tournaments) {
    assert!(world.tournament().level_tests_drawn());
}

/// Checks that the tournament decides a level test on net games and hoops.
///
/// # Panics
///
/// Where the scenario has no tournament, or it draws one.
#[then("the tournament decides a level test on net games and hoops")]
fn the_tournament_decides_a_level_test_on_net_games_and_hoops(world: &mut Tournaments) {
    assert!(!world.tournament().level_tests_drawn());
}

/// Checks that the tournament is, or is not, a national event.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament is (not )?a national event$")]
fn the_tournament_is_a_national_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().national(), not.is_empty());
}

/// Checks that the tournament is, or is not, an international event.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament is (not )?an international event$")]
fn the_tournament_is_an_international_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().international(), not.is_empty());
}

/// Checks that the tournament is archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not.
#[then("the tournament is archived")]
fn the_tournament_is_archived(world: &mut Tournaments) {
    assert!(world.tournament().archived());
}

/// Checks that the tournament is not archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is.
#[then("the tournament is not archived")]
fn the_tournament_is_not_archived(world: &mut Tournaments) {
    assert!(!world.tournament().archived());
}

/// Checks that the tournament is found at `address`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is found at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is found at {string}")]
fn the_tournament_is_found_at(world: &mut Tournaments, address: String) {
    assert_eq!(world.tournament().address().to_string(), address);
}

/// Checks that the tournament has been found at `address`, now or before.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has never been found there.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has been found at {string}")]
fn the_tournament_has_been_found_at(world: &mut Tournaments, address: String) {
    let addresses: Vec<String> = world
        .tournament()
        .addresses()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        addresses.contains(&address),
        "it has been found at {addresses:?}"
    );
}

/// Checks that the tournament has been found at `count` addresses.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has been found at another number.
#[then(regex = r"^the tournament has been found at (\d+) addresse?s?$")]
fn the_tournament_has_been_found_at_addresses(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().addresses().len(), count);
}

/// Checks that whoever asks may write to the tournament's managers.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named, the scenario has no tournament, or
/// whoever asks may not.
#[then(expr = "it may write to the tournament's managers")]
fn it_may_write_to_the_managers(world: &mut Tournaments) {
    let by = world.by();
    assert!(world.tournament().may_write_to_managers(&by));
}

/// Checks that whoever asks may not write to the tournament's managers.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named, the scenario has no tournament, or
/// whoever asks may.
#[then(expr = "it may not write to the tournament's managers")]
fn it_may_not_write_to_the_managers(world: &mut Tournaments) {
    let by = world.by();
    assert!(!world.tournament().may_write_to_managers(&by));
}

/// Checks that the account `written` manages the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account does not
/// manage it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} manages the tournament")]
fn the_account_manages_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .manages(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` does not manage the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account manages
/// it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} does not manage the tournament")]
fn the_account_does_not_manage_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .manages(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` scores the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account does not
/// score it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} scores the tournament")]
fn the_account_scores_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .scores(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` does not score the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account scores
/// it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} does not score the tournament")]
fn the_account_does_not_score_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .scores(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the tournament has `count` managers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has another number.
#[then(regex = r"^the tournament has (\d+) managers?$")]
fn the_tournament_has_managers(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().managers().len(), count);
}

/// Checks that the tournament has no scorers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then("the tournament has no scorers")]
fn the_tournament_has_no_scorers(world: &mut Tournaments) {
    assert!(world.tournament().scorers().is_empty());
}

// A refusal is of a name or a slug when one is made that could not be a tournament's, and of
// the tournament when it will not do what it is asked: the scenario says which in its words,
// and either way it is a code.
/// Checks that what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Tournaments, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

/// Checks that nothing asked was refused.
///
/// # Panics
///
/// Where something was.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Tournaments) {
    assert_eq!(world.refusal, None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The features run are the
    // aggregate's, as `aggregate_features` chooses them.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/tournaments/tournament"
    );
    futures::executor::block_on(
        Tournaments::cucumber()
            .fail_on_skipped()
            .filter_run_and_exit(features, |feature, _, _| {
                feature
                    .path
                    .as_deref()
                    .is_some_and(|path| aggregate_features::is_the_aggregates(path, file!()))
            }),
    );
}
