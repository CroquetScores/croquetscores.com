// The steps of the tournament's features, carried out against
// rust/crates/domain/src/tournaments/tournament.rs. Not a harness of cargo's: cucumber reads
// the features and calls these, and there are no tests besides (AI.md section 1).
use std::collections::{HashMap, HashSet};

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::common::orders::Direction;
use croquetscores_domain::common::read_only_date::ReadOnlyDate;
use croquetscores_domain::common::slug::Slug;
use croquetscores_domain::common::validation::Code;
use croquetscores_domain::common::website::Website;
use croquetscores_domain::events::{
    BlockAdded, CompetitionArchived, CompetitionMoved, CompetitionsSpacedOut, Event, KnockoutAdded,
    Maybe, Number, SwissAdded, TeamAdded, TeamMoved, TeamPlayerAdded, TeamPlayerMoved,
    TeamPlayerUpdated, TeamPlayersSpacedOut, TeamUpdated, TeamsSpacedOut, TestAdded,
    TournamentArchived, TournamentPlayerAdded, TournamentPlayerMoved, TournamentPlayerUpdated,
    TournamentPlayersSpacedOut,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team::{Team, TeamDetails};
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape, KnockoutRoundsPlayed,
    TestDetails, TestPlayed,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentDetails};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_name::TournamentName;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use cucumber::{World, given, then, when};

// What a scenario says of a tournament, each part written as the feature writes it. What it
// leaves unsaid is a tournament that is well made, so that what is refused is only ever what
// the scenario named. The region and the subtitle are `Some(None)` when a scenario says there
// is none, and `None` when it says nothing.
#[derive(Debug, Default, Clone)]
struct Said {
    website: Option<String>,
    name: Option<String>,
    starts: Option<i64>,
    finishes: Option<i64>,
    format: Option<String>,
    sport: Option<String>,
    country: Option<String>,
    region: Option<Option<String>>,
    subtitle: Option<Option<String>>,
    level_tests_drawn: Option<bool>,
    national: Option<bool>,
    international: Option<bool>,
}

// The details of a tournament, made and owned, to be borrowed as `TournamentDetails`.
struct Made {
    website: Website,
    name: TournamentName,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    format: TournamentFormat,
    sport: Sport,
    country: croquetscores_domain::tournaments::value_objects::country::Country,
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

fn code_of<C: Code>(
    refusal: croquetscores_domain::common::validation::ValidationError<C>,
) -> String {
    refusal.code().as_str().to_owned()
}

// The details of a tournament that is as `said` says, and otherwise well made: the Spring
// Open, in the first sport and the first format its site offers, from 3 to 5 October 2026, in
// Victoria. A tournament whose start is said and whose finish is not finishes when it starts,
// so that saying one never makes the other wrong.
fn made_of(said: &Said) -> Result<Made, String> {
    let website = Website::from(said.website.as_deref().unwrap_or("croquetscores.com"))
        .map_err(|why| why.code().to_owned())?;
    let country = Countries::there_are()
        .find(said.country.as_deref().unwrap_or("au"))
        .expect("a country")
        .clone();
    let region = match &said.region {
        Some(region) => region.clone(),
        None if country.code() == "au" => Some("vic".to_owned()),
        None => Some(country.regions()[0].code().to_owned()),
    };
    let starts = said.starts.unwrap_or(SPRING_OPEN_STARTS);
    let finishes = said.finishes.unwrap_or(if said.starts.is_none() {
        SPRING_OPEN_FINISHES
    } else {
        starts
    });
    let default_sport =
        if website.site() == croquetscores_domain::common::website::Site::GateballScores {
            "gb"
        } else {
            "ac"
        };
    Ok(Made {
        website,
        name: TournamentName::from(said.name.as_deref().unwrap_or("Spring Open"))
            .map_err(code_of)?,
        starts: ReadOnlyDate::from_millis(starts).expect("a moment"),
        finishes: ReadOnlyDate::from_millis(finishes).expect("a moment"),
        format: TournamentFormat::from(said.format.as_deref().unwrap_or("Standard"))
            .map_err(code_of)?,
        sport: Sport::from(said.sport.as_deref().unwrap_or(default_sport)).map_err(code_of)?,
        country,
        region,
        subtitle: match &said.subtitle {
            Some(Some(text)) => TournamentSubtitle::from(text).map_err(code_of)?,
            _ => None,
        },
        level_tests_drawn: said.level_tests_drawn,
        national: said.national,
        international: said.international,
    })
}

// What a scenario says a player is to be added as, or updated to, each as the feature writes
// it. What it leaves unsaid is left out.
#[derive(Debug, Default, Clone)]
struct PlayerSaid {
    id: Option<String>,
    name: Option<String>,
    representing: Option<String>,
    flag: Option<String>,
    handicap: Option<String>,
    world_ranking_name: Option<String>,
}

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
    // The players, by name, that whatever asks says have played games.
    players_with_games: HashSet<String>,
    // The account the Background names, which created the tournament and so manages it.
    account: Option<AccountId>,
    // Who asks, where the scenario says, which is the account of the Background otherwise.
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
    // A stream the scenario made by hand, for what no tournament would have recorded.
    kept: Option<Vec<Event>>,
    taken: HashSet<String>,
    tournament: Option<Tournament>,
    refusal: Option<String>,
}

impl Tournaments {
    fn creator(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    fn by(&self) -> Asker {
        self.asker
            .clone()
            .unwrap_or_else(|| Asker::Account(self.creator()))
    }

    fn at(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    fn id(&mut self) -> TournamentId {
        self.id.get_or_insert_with(TournamentId::mint).clone()
    }

    fn tournament(&self) -> &Tournament {
        self.tournament
            .as_ref()
            .unwrap_or_else(|| panic!("there is no tournament: {:?}", self.refusal))
    }

    fn taken(&self) -> impl Fn(&TournamentAddress) -> bool + '_ {
        |address| self.taken.contains(&address.to_string())
    }

    // The creating of the tournament a stream begins with, as the stream says it was created,
    // or brought over: made by the tournament itself, so that what the stream holds is only
    // ever what a tournament could have recorded.
    fn creation(&mut self, said: &Said) -> Event {
        let made = made_of(said).expect("a tournament that can be made");
        let by = Asker::Account(self.creator());
        let (id, at) = (self.id(), self.at());
        let mut tournament = match &self.brought_over_at {
            None => Tournament::create(id, made.website, &made.details(), &|_| false, &by, at),
            Some(slug) => Tournament::bring_over(
                id,
                made.website,
                &made.details(),
                &Slug::read(slug).expect("a slug"),
                &by,
                at,
            ),
        }
        .expect("a tournament that can be created");
        tournament.hand_over().remove(0)
    }

    fn stream(&mut self) -> Vec<Event> {
        if let Some(kept) = &self.kept {
            return kept.clone();
        }
        let said = self.created.clone().expect("no stream has been begun");
        let mut stream = vec![self.creation(&said)];
        stream.extend(self.later.clone());
        stream
    }

    fn rebuilt(&mut self) -> Result<Tournament, String> {
        let (id, stream) = (self.id(), self.stream());
        Tournament::from_stream(id, &stream).map_err(|refusal| refusal.code().to_owned())
    }

    fn keep(&mut self, made: Result<Tournament, String>) {
        match made {
            Ok(tournament) => self.tournament = Some(tournament),
            Err(code) => self.refusal = Some(code),
        }
    }

    // That `happening` happened to the tournament after everything the stream holds already:
    // done to the tournament the stream leaves, so that it records what a tournament would
    // have.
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
    // expects that, so a refusal is kept rather than raised.
    fn ask(
        &mut self,
        asking: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), String>,
    ) {
        let (by, at) = (self.by(), self.at());
        let tournament = self.tournament.as_mut().expect("there is no tournament");
        if let Err(code) = asking(tournament, &by, at) {
            self.refusal = Some(code);
        }
    }

    // What the scenario says the tournament is, as one created is said. One whose start is
    // unsaid starts at the scenario's moment: a tournament is brought over as created when it
    // started, years ago, and one starting in the year the steps otherwise give would be
    // refused as starting after next year.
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

    // What `tournament` is, said again with what the update changes. What an update says of
    // level tests is what the tournament was created saying of them, and left unsaid when it
    // was created without saying, so that it is decided again by the update as it was by
    // creating it.
    fn update_of(&self, tournament: &Tournament, changed: &Said) -> Result<Made, String> {
        let said_level_tests = self
            .created
            .as_ref()
            .and_then(|said| said.level_tests_drawn);
        let region = changed
            .region
            .clone()
            .unwrap_or_else(|| tournament.region().map(|region| region.code().to_owned()));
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
            region: Some(region),
            subtitle: match &changed.subtitle {
                Some(subtitle) => Some(subtitle.clone()),
                None => Some(
                    tournament
                        .subtitle()
                        .map(|subtitle| subtitle.markdown().to_owned()),
                ),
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

// The stream ----------------------------------------------------------------

#[given(expr = "the account {string}")]
fn the_account(world: &mut Tournaments, written: String) {
    world.account = Some(AccountId::read(&written).expect("an account"));
}

#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Tournaments, count: i64) {
    world.moment = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

#[given(expr = "the tournament id {string}")]
fn the_tournament_id(world: &mut Tournaments, written: String) {
    world.id = Some(TournamentId::read(&written).expect("a tournament id"));
}

#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Tournaments, written: String) {
    world.asker = Some(Asker::Account(
        AccountId::read(&written).expect("an account"),
    ));
}

#[given("that account administers the site")]
fn that_account_administers_the_site(world: &mut Tournaments) {
    let account = world.by().account().clone();
    world.asker = Some(Asker::Administrator(account));
}

#[given(expr = "the address {string} is taken")]
fn the_address_is_taken(world: &mut Tournaments, address: String) {
    world.taken.insert(address);
}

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
    world.creating.region = Some(Some(region));
}

#[given("no region")]
fn no_region(world: &mut Tournaments) {
    world.creating.region = Some(None);
}

#[given(expr = "the subtitle {string}")]
fn the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.creating.subtitle = Some(Some(subtitle));
}

#[given("no subtitle")]
fn no_subtitle(world: &mut Tournaments) {
    world.creating.subtitle = Some(None);
}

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

#[given("nothing is said of whether the tournament is national")]
fn nothing_is_said_of_whether_national(world: &mut Tournaments) {
    assert!(world.creating.national.is_none());
}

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

// Created in the year and the sport an address says, and named so that its name makes its
// slug: the Spring Open is found at "spring-open".
#[given(expr = "a stream where a tournament was created at {string}")]
fn a_stream_where_a_tournament_was_created_at(world: &mut Tournaments, written: String) {
    let address = TournamentAddress::read(&written).expect("an address");
    let year = i64::from(address.year());
    let moment = |day: &str| {
        ReadOnlyDate::from_iso_string(&format!("{year}-{day}T00:00:00.000Z"))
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

// Said of the tournament the stream begins with, after the step that begins it.
fn created_also(world: &mut Tournaments, also: impl FnOnce(&mut Said)) {
    also(world.created.as_mut().expect("no stream has been begun"));
}

#[given(expr = "it was created in the region {string}")]
fn it_was_created_in_the_region(world: &mut Tournaments, region: String) {
    created_also(world, |said| said.region = Some(Some(region)));
}

#[given("it was created in no region")]
fn it_was_created_in_no_region(world: &mut Tournaments) {
    created_also(world, |said| said.region = Some(None));
}

#[given("it was created drawing a level test")]
fn it_was_created_drawing_a_level_test(world: &mut Tournaments) {
    created_also(world, |said| said.level_tests_drawn = Some(true));
}

#[given("a stream where a tournament was created with no subtitle")]
fn a_stream_where_a_tournament_was_created_with_no_subtitle(world: &mut Tournaments) {
    world.created_as(Said {
        subtitle: Some(None),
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

// A stream that does not begin by creating the tournament, so is not a tournament's.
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

#[given("it was archived")]
fn it_was_archived(world: &mut Tournaments) {
    world.happened(|tournament, by, at| {
        tournament
            .archive(by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[given("it was restored")]
fn it_was_restored(world: &mut Tournaments) {
    world.happened(|tournament, by, at| {
        tournament
            .restore(by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[given(expr = "the account {string} was made a manager of it")]
fn the_account_was_made_a_manager_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament
            .add_manager(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[given(expr = "the account {string} was taken off its managers")]
fn the_account_was_taken_off_its_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament
            .remove_manager(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[given(expr = "the account {string} was made a scorer of it")]
fn the_account_was_made_a_scorer_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament
            .add_scorer(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[given(expr = "the account {string} was taken off its scorers")]
fn the_account_was_taken_off_its_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament
            .remove_scorer(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

// Updated, with only what the step says changed, as it would be updated by asking.
fn updated_with(world: &mut Tournaments, changed: Said) {
    let taken = world.taken.clone();
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let made = world.update_of(&tournament, &changed).expect("details");
    world.happened(|tournament, by, at| {
        tournament
            .update(
                &made.details(),
                &|address| taken.contains(&address.to_string()),
                by,
                at,
            )
            .map_err(|why| why.code().to_owned())
    });
}

#[given(expr = "it was updated with the name {string}")]
fn it_was_updated_with_the_name(world: &mut Tournaments, name: String) {
    updated_with(
        world,
        Said {
            name: Some(name),
            ..Said::default()
        },
    );
}

#[given(expr = "it was updated with the sport {string}")]
fn it_was_updated_with_the_sport(world: &mut Tournaments, sport: String) {
    updated_with(
        world,
        Said {
            sport: Some(sport),
            ..Said::default()
        },
    );
}

// What was kept, written over after the fact, so that a stream is one the old site would have
// refused. Said of the last thing kept, which is what the scenario has just made.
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

// A tournament kept before whether it draws a level test was kept at all.
#[given("the creation was kept without whether a level test is drawn")]
fn the_creation_was_kept_without_whether_a_level_test_is_drawn(world: &mut Tournaments) {
    let mut stream = world.stream();
    match stream.first_mut() {
        Some(Event::TournamentCreated(event)) => event.level_tests_drawn = None,
        other => panic!("not a tournament being created: {other:?}"),
    }
    world.kept = Some(stream);
}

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
    world.updating.region = Some(Some(region));
}

#[given("the update puts it in no region")]
fn the_update_puts_it_in_no_region(world: &mut Tournaments) {
    world.updating.region = Some(None);
}

#[given(expr = "the update gives it the subtitle {string}")]
fn the_update_gives_it_the_subtitle(world: &mut Tournaments, subtitle: String) {
    world.updating.subtitle = Some(Some(subtitle));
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

#[when("a tournament is created")]
fn a_tournament_is_created(world: &mut Tournaments) {
    let made = made_of(&world.creating);
    let (id, by, at) = (world.id(), Asker::Account(world.creator()), world.at());
    let made = made.and_then(|made| {
        let taken = world.taken();
        Tournament::create(id, made.website, &made.details(), &taken, &by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
    world.keep(made);
}

#[when(expr = "a tournament is brought over at the slug {string}")]
fn a_tournament_is_brought_over_at_the_slug(world: &mut Tournaments, slug: String) {
    let made = made_of(&world.said_of_bringing_over());
    let (id, by, at) = (world.id(), Asker::Account(world.creator()), world.at());
    let made = made.and_then(|made| {
        let slug = Slug::read(&slug).map_err(|refusal| refusal.code().to_owned())?;
        Tournament::bring_over(id, made.website, &made.details(), &slug, &by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
    world.keep(made);
}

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
            .map_err(|refusal| refusal.code().to_owned())
    });
}

#[when("somebody archives the tournament")]
fn somebody_archives_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, by, at| {
        tournament
            .archive(by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when("the tournament is restored")]
fn the_tournament_is_restored(world: &mut Tournaments) {
    world.ask(|tournament, by, at| {
        tournament
            .restore(by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when(expr = "the account {string} is made a manager")]
fn the_account_is_made_a_manager(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.ask(|tournament, by, at| {
        tournament
            .add_manager(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when(expr = "the account {string} is taken off the managers")]
fn the_account_is_taken_off_the_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.ask(|tournament, by, at| {
        tournament
            .remove_manager(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when(expr = "the account {string} is made a scorer")]
fn the_account_is_made_a_scorer(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.ask(|tournament, by, at| {
        tournament
            .add_scorer(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when(expr = "the account {string} is taken off the scorers")]
fn the_account_is_taken_off_the_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::read(&written).expect("an account");
    world.ask(|tournament, by, at| {
        tournament
            .remove_scorer(&account, by, at)
            .map_err(|why| why.code().to_owned())
    });
}

#[when("the tournament's manager notes are written")]
fn the_tournaments_manager_notes_are_written(world: &mut Tournaments) {
    world.ask(|tournament, by, _| {
        tournament
            .allow_writing_manager_notes(by)
            .map_err(|why| why.code().to_owned())
    });
}

#[when("commentary is written on the tournament")]
fn commentary_is_written_on_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, _, _| {
        tournament
            .allow_writing_commentary()
            .map_err(|why| why.code().to_owned())
    });
}

// What it recorded, and what it is ---------------------------------------------

#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().recorded().len(), count);
}

fn first_recorded_is(world: &Tournaments, is: impl FnOnce(&Event) -> bool) {
    let recorded = world.tournament().recorded();
    assert!(recorded.first().is_some_and(is), "{recorded:?}");
}

#[then("the first thing it recorded is its creation")]
fn the_first_thing_it_recorded_is_its_creation(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentCreated(_)));
}

#[then("the first thing it recorded is its update")]
fn the_first_thing_it_recorded_is_its_update(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentUpdated(_)));
}

#[then("the first thing it recorded is its archiving")]
fn the_first_thing_it_recorded_is_its_archiving(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentArchived(_)));
}

#[then("the first thing it recorded is its restoring")]
fn the_first_thing_it_recorded_is_its_restoring(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentRestored(_)));
}

#[then("the first thing it recorded is a manager being made")]
fn the_first_thing_it_recorded_is_a_manager_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerAdded(_)));
}

#[then("the first thing it recorded is a manager being taken off")]
fn the_first_thing_it_recorded_is_a_manager_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerRemoved(_)));
}

#[then("the first thing it recorded is a scorer being made")]
fn the_first_thing_it_recorded_is_a_scorer_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerAdded(_)));
}

#[then("the first thing it recorded is a scorer being taken off")]
fn the_first_thing_it_recorded_is_a_scorer_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerRemoved(_)));
}

#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Tournaments, account: String) {
    let recorded = world.tournament().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    assert!(
        recorded.iter().all(|event| event.created_by() == account),
        "{recorded:?}"
    );
}

#[then(expr = "it is known by {string}")]
fn it_is_known_by(world: &mut Tournaments, id: String) {
    assert_eq!(world.tournament().id().value(), id);
}

#[then(expr = "the tournament is on the website {string}")]
fn the_tournament_is_on_the_website(world: &mut Tournaments, host: String) {
    assert_eq!(world.tournament().website().host(), host);
}

#[then(expr = "the tournament is called {string}")]
fn the_tournament_is_called(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().name().as_str(), name);
}

#[then(expr = "the tournament starts at {string}")]
fn the_tournament_starts_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().starts().to_iso_string(), moment);
}

#[then(expr = "the tournament finishes at {string}")]
fn the_tournament_finishes_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().finishes().to_iso_string(), moment);
}

#[then(expr = "the tournament is played in the format {string}")]
fn the_tournament_is_played_in_the_format(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().format().name(), name);
}

#[then(expr = "the tournament is played in the sport {string}")]
fn the_tournament_is_played_in_the_sport(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().sport().code(), code);
}

#[then(expr = "the tournament is played in the country {string}")]
fn the_tournament_is_played_in_the_country(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().country().code(), code);
}

#[then(expr = "the tournament is played in the region {string}")]
fn the_tournament_is_played_in_the_region(world: &mut Tournaments, code: String) {
    assert_eq!(
        world.tournament().region().map(|region| region.code()),
        Some(code.as_str())
    );
}

#[then("the tournament is played in no region")]
fn the_tournament_is_played_in_no_region(world: &mut Tournaments) {
    assert!(world.tournament().region().is_none());
}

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

#[then("the tournament has no subtitle")]
fn the_tournament_has_no_subtitle(world: &mut Tournaments) {
    assert!(world.tournament().subtitle().is_none());
}

#[then("the tournament draws a level test")]
fn the_tournament_draws_a_level_test(world: &mut Tournaments) {
    assert!(world.tournament().level_tests_drawn());
}

#[then("the tournament decides a level test on net games and hoops")]
fn the_tournament_decides_a_level_test_on_net_games_and_hoops(world: &mut Tournaments) {
    assert!(!world.tournament().level_tests_drawn());
}

#[then(regex = r"^the tournament is (not )?a national event$")]
fn the_tournament_is_a_national_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().national(), not.is_empty());
}

#[then(regex = r"^the tournament is (not )?an international event$")]
fn the_tournament_is_an_international_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().international(), not.is_empty());
}

#[then("the tournament is archived")]
fn the_tournament_is_archived(world: &mut Tournaments) {
    assert!(world.tournament().archived());
}

#[then("the tournament is not archived")]
fn the_tournament_is_not_archived(world: &mut Tournaments) {
    assert!(!world.tournament().archived());
}

#[then(expr = "the tournament is found at {string}")]
fn the_tournament_is_found_at(world: &mut Tournaments, address: String) {
    assert_eq!(world.tournament().address().to_string(), address);
}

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

#[then(regex = r"^the tournament has been found at (\d+) addresse?s?$")]
fn the_tournament_has_been_found_at_addresses(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().addresses().len(), count);
}

#[then(expr = "the account {string} manages the tournament")]
fn the_account_manages_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .manages(&AccountId::read(&written).expect("an account"))
    );
}

#[then(expr = "the account {string} does not manage the tournament")]
fn the_account_does_not_manage_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .manages(&AccountId::read(&written).expect("an account"))
    );
}

#[then(expr = "the account {string} scores the tournament")]
fn the_account_scores_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .scores(&AccountId::read(&written).expect("an account"))
    );
}

#[then(expr = "the account {string} does not score the tournament")]
fn the_account_does_not_score_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .scores(&AccountId::read(&written).expect("an account"))
    );
}

#[then(regex = r"^the tournament has (\d+) managers?$")]
fn the_tournament_has_managers(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().managers().len(), count);
}

#[then("the tournament has no scorers")]
fn the_tournament_has_no_scorers(world: &mut Tournaments) {
    assert!(world.tournament().scorers().is_empty());
}

// A refusal is of a name or a slug when one is made that could not be a tournament's, and of
// the tournament when it will not do what it is asked: the scenario says which in its words,
// and either way it is a code.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Tournaments, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Tournaments) {
    assert_eq!(world.refusal, None);
}

// Players ------------------------------------------------------------------------

fn player_named(tournament: &Tournament, name: &str) -> TournamentPlayer {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("the tournament has no player {name}"))
        .clone()
}

fn player_id(written: &str) -> TournamentPlayerId {
    TournamentPlayerId::read(written).expect("a tournament player id")
}

fn code(refusal: &croquetscores_domain::tournaments::tournament::TournamentError) -> String {
    refusal.code().to_owned()
}

impl Tournaments {
    // Kept in the stream the scenario made by hand where there is one, and after what the
    // tournament was created as where there is not.
    fn push_kept(&mut self, event: Event) {
        match &mut self.kept {
            Some(kept) => kept.push(event),
            None => self.later.push(event),
        }
    }

    fn player_named(&mut self, name: &str) -> TournamentPlayer {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        player_named(&tournament, name)
    }
}

#[given(expr = "the tournament player id {string}")]
fn the_tournament_player_id(world: &mut Tournaments, id: String) {
    world.player.id = Some(id);
}

#[given(expr = "the player is to represent {string}")]
fn the_player_is_to_represent(world: &mut Tournaments, representing: String) {
    world.player.representing = Some(representing);
}

#[given(expr = "the player is to fly the flag {string}")]
fn the_player_is_to_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.player.flag = Some(flag);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn the_player_is_to_have_the_world_ranking_name(world: &mut Tournaments, name: String) {
    world.player.world_ranking_name = Some(name);
}

#[given(expr = "a stream where a tournament was created in the sport {string}")]
fn a_stream_where_a_tournament_was_created_in_the_sport(world: &mut Tournaments, sport: String) {
    world.created_as(Said {
        sport: Some(sport),
        ..Said::default()
    });
}

fn add_player_as(world: &mut Tournaments, name: &str, id: TournamentPlayerId) {
    let said = world.player.clone();
    world.happened(|tournament, by, at| {
        tournament
            .add_player(
                id,
                &TournamentPlayerDetails {
                    name,
                    representing: said.representing.as_deref(),
                    handicap: said.handicap.as_deref(),
                    flag: said.flag.as_deref(),
                    world_ranking_name: said.world_ranking_name.as_deref(),
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} was added to it")]
fn the_player_was_added_to_it(world: &mut Tournaments, name: String) {
    add_player_as(world, &name, TournamentPlayerId::mint());
}

#[given(expr = "the player {string} was added to it as {string}")]
fn the_player_was_added_to_it_as(world: &mut Tournaments, name: String, id: String) {
    // Said of the player by their name only, as the feature says.
    let said = std::mem::take(&mut world.player);
    add_player_as(world, &name, player_id(&id));
    world.player = said;
}

#[given(expr = "the player {string} was archived")]
fn the_player_was_archived(world: &mut Tournaments, name: String) {
    let id = world.player_named(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .archive_player(&id, false, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} was restored")]
fn the_player_was_restored(world: &mut Tournaments, name: String) {
    let id = world.player_named(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .restore_player(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} was updated to be called {string}")]
fn the_player_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let id = world.player_named(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_player(
                &id,
                &TournamentPlayerDetails {
                    name: &called,
                    ..TournamentPlayerDetails::default()
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} was updated to be known in the world rankings as {string}")]
fn the_player_was_updated_to_be_known_as(world: &mut Tournaments, name: String, known: String) {
    let id = world.player_named(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_player(
                &id,
                &TournamentPlayerDetails {
                    name: &name,
                    world_ranking_name: Some(&known),
                    ..TournamentPlayerDetails::default()
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

// Kept as nothing asked of the tournament would have kept it, which is what the old site is
// held to reading.
#[given(expr = "the player {string} was kept as updated to be called {string}")]
fn the_player_was_kept_as_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    called: String,
) {
    // A player of the tournament, or else of the team that holds one of that name, as a team's
    // player's update is kept.
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    if !tournament
        .players()
        .iter()
        .any(|player| player.name().as_str() == name)
    {
        let team = team_having(&tournament, &name);
        let player = team_player_named(&team, &name);
        let (by, at) = world.kept_by();
        world.push_kept(Event::TeamPlayerUpdated(TeamPlayerUpdated {
            created_by: by,
            occurred_at: at,
            team_id: team.id().to_string(),
            player_id: player.id().to_string(),
            name: called,
            world_ranking_name: None,
        }));
        return;
    }
    let id = world.player_named(&name).id().to_string();
    let (by, at) = (world.creator().to_string(), world.at().to_iso_string());
    world.push_kept(Event::TournamentPlayerUpdated(TournamentPlayerUpdated {
        created_by: by,
        occurred_at: at,
        player_id: id,
        name: called,
        representing: None,
        handicap: None,
        flag: None,
        world_ranking_name: None,
    }));
}

#[given(expr = "the player {string} was moved to the order {int}")]
fn the_player_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let id = world.player_named(&name).id().to_string();
    let (by, at) = (world.creator().to_string(), world.at().to_iso_string());
    world.push_kept(Event::TournamentPlayerMoved(TournamentPlayerMoved {
        created_by: by,
        occurred_at: at,
        player_id: id,
        order: Number::from(order),
    }));
}

// Kept as nothing asked of the tournament would have kept it.
#[given(expr = "the player {string} was kept as added as {string}")]
fn the_player_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = (world.creator().to_string(), world.at().to_iso_string());
    world.push_kept(Event::TournamentPlayerAdded(TournamentPlayerAdded {
        created_by: by,
        occurred_at: at,
        player_id: id,
        name,
        slug: "a-player".to_owned(),
        representing: None,
        handicap: None,
        flag: None,
        world_ranking_name: None,
        order: Number::from(50_000),
    }));
}

#[given("the players were spaced out")]
fn the_players_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    // In the order the domain spaces them out in: lowest order first, the archived among them.
    let mut players = tournament.players();
    players.sort_by_key(|player| player.order());
    let player_ids = players
        .iter()
        .map(|player| player.id().to_string())
        .collect();
    let (by, at) = (world.creator().to_string(), world.at().to_iso_string());
    world.push_kept(Event::TournamentPlayersSpacedOut(
        TournamentPlayersSpacedOut {
            created_by: by,
            occurred_at: at,
            player_ids,
        },
    ));
}

#[given(expr = "the player {string} has played no games")]
fn the_player_has_played_no_games(world: &mut Tournaments, name: String) {
    world.players_with_games.remove(&name);
}

#[given(expr = "the player {string} has played games")]
fn the_player_has_played_games(world: &mut Tournaments, name: String) {
    world.players_with_games.insert(name);
}

#[given(expr = "the update calls the player {string}")]
fn the_update_calls_the_player(world: &mut Tournaments, name: String) {
    world.player_update.name = Some(name);
}

#[given(expr = "the update has the player represent {string}")]
fn the_update_has_the_player_represent(world: &mut Tournaments, representing: String) {
    world.player_update.representing = Some(representing);
}

#[given(expr = "the update has the player fly the flag {string}")]
fn the_update_has_the_player_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.player_update.flag = Some(flag);
}

#[given(expr = "the update gives the player the handicap {string}")]
fn the_update_gives_the_player_the_handicap(world: &mut Tournaments, handicap: String) {
    world.player_update.handicap = Some(handicap);
}

#[given(expr = "the update gives the player the world ranking name {string}")]
fn the_update_gives_the_player_the_world_ranking_name(world: &mut Tournaments, name: String) {
    world.player_update.world_ranking_name = Some(name);
}

#[given(expr = "that account is a world ranking officer for {string}")]
fn that_account_is_a_world_ranking_officer_for(world: &mut Tournaments, sport: String) {
    let account = world.by().account().clone();
    world.asker = Some(Asker::WorldRankingOfficer {
        account,
        sports: vec![sport],
    });
}

// What was kept, written over after the fact, said of a player's events.
#[given(expr = "the last thing kept has the player {word} {string}")]
fn the_last_thing_kept_has_the_player(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let order = || {
        Number::from_f64(kept.parse::<f64>().expect("an order"))
            .map(|number| {
                // A whole number is written as one, as the old site writes it.
                if number.as_f64().is_some_and(|value| value.fract() == 0.0) {
                    Number::from(kept.parse::<f64>().expect("an order") as i64)
                } else {
                    number
                }
            })
            .expect("an order")
    };
    match (last, thing.as_str()) {
        (Event::TournamentPlayerAdded(event), "id") => event.player_id = kept,
        (Event::TournamentPlayerAdded(event), "name") => event.name = kept,
        (Event::TournamentPlayerAdded(event), "flag") => event.flag = Some(kept),
        (Event::TournamentPlayerAdded(event), "slug") => event.slug = kept,
        (Event::TournamentPlayerAdded(event), "order") => event.order = order(),
        (Event::TournamentPlayerAdded(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerUpdated(event), "id") => event.player_id = kept,
        (Event::TournamentPlayerUpdated(event), "name") => event.name = kept,
        (Event::TournamentPlayerUpdated(event), "flag") => event.flag = Some(kept),
        (Event::TournamentPlayerUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerArchived(event), "order") => event.order = order(),
        (Event::TournamentPlayerArchived(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerMoved(event), "order") => event.order = order(),
        (Event::TournamentPlayerMoved(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerRestored(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayersSpacedOut(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

#[given("the last thing kept is of a player the tournament does not have")]
fn the_last_thing_kept_is_of_a_player_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TournamentPlayerId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TournamentPlayerUpdated(event) => event.player_id = nobody,
        Event::TournamentPlayerArchived(event) => event.player_id = nobody,
        Event::TournamentPlayerRestored(event) => event.player_id = nobody,
        Event::TournamentPlayerMoved(event) => event.player_id = nobody,
        Event::TournamentPlayersSpacedOut(event) => event.player_ids[0] = nobody,
        other => panic!("not what is kept of a player: {other:?}"),
    }
    world.kept = Some(stream);
}

// What it is asked of a player ------------------------------------------------------

#[when(expr = "the player {string} is added")]
fn the_player_is_added(world: &mut Tournaments, name: String) {
    let said = world.player.clone();
    let id = said
        .id
        .as_deref()
        .map_or_else(TournamentPlayerId::mint, player_id);
    world.ask(|tournament, by, at| {
        tournament
            .add_player(
                id,
                &TournamentPlayerDetails {
                    name: &name,
                    representing: said.representing.as_deref(),
                    handicap: None,
                    flag: said.flag.as_deref(),
                    world_ranking_name: said.world_ranking_name.as_deref(),
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

// What `player` is, said again with what the scenario's update changes.
fn update_details<'a>(
    said: &'a PlayerSaid,
    player: Option<&'a TournamentPlayer>,
    flag: Option<&'a str>,
    name: &'a str,
) -> TournamentPlayerDetails<'a> {
    TournamentPlayerDetails {
        name: said.name.as_deref().unwrap_or(name),
        representing: said
            .representing
            .as_deref()
            .or(player.and_then(TournamentPlayer::representing)),
        handicap: said
            .handicap
            .as_deref()
            .or(player.and_then(TournamentPlayer::handicap)),
        flag: said.flag.as_deref().or(flag),
        world_ranking_name: said.world_ranking_name.as_deref(),
    }
}

fn update_the_player(
    world: &mut Tournaments,
    id: TournamentPlayerId,
    player: Option<TournamentPlayer>,
) {
    let said = world.player_update.clone();
    let name = player.as_ref().map_or_else(
        || "Sam Someone".to_owned(),
        |player| player.name().to_string(),
    );
    let flag = player
        .as_ref()
        .and_then(|player| player.flag().map(ToString::to_string));
    let world_ranking_name = player
        .as_ref()
        .and_then(|player| player.world_ranking_name().map(ToString::to_string));
    world.ask(|tournament, by, at| {
        let mut details = update_details(&said, player.as_ref(), flag.as_deref(), &name);
        details.world_ranking_name = said
            .world_ranking_name
            .as_deref()
            .or(world_ranking_name.as_deref());
        tournament
            .update_player(&id, &details, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is updated")]
fn the_player_is_updated(world: &mut Tournaments, name: String) {
    let player = player_named(world.tournament(), &name);
    update_the_player(world, player.id().clone(), Some(player));
}

#[when(expr = "the player {string} is updated by their id")]
fn the_player_is_updated_by_their_id(world: &mut Tournaments, id: String) {
    update_the_player(world, player_id(&id), None);
}

#[when(expr = "the player {string} is archived")]
fn the_player_is_archived(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let has_games = world.players_with_games.contains(&name);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, has_games, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is archived by their id")]
fn the_player_is_archived_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, false, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is restored")]
fn the_player_is_restored(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    world.ask(|tournament, by, at| {
        tournament
            .restore_player(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is restored by their id")]
fn the_player_is_restored_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .restore_player(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(regex = r#"^the player "([^"]*)" is moved (up|down)$"#)]
fn the_player_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, direction, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is moved up by their id")]
fn the_player_is_moved_up_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, Direction::Up, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the world ranking name of the player {string} is changed to {string}")]
fn the_world_ranking_name_of_the_player_is_changed_to(
    world: &mut Tournaments,
    name: String,
    changed: String,
) {
    // A player there is not is found by a name the tournament has no player of, and so by an
    // id it has none of.
    let id = world
        .tournament()
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map_or_else(TournamentPlayerId::mint, |player| player.id().clone());
    world.ask(|tournament, by, at| {
        tournament
            .change_world_ranking_name(&id, &changed, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

// What it recorded, and what the players are ------------------------------------------

#[then("the first thing it recorded is a player being added")]
fn the_first_thing_it_recorded_is_a_player_being_added(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerAdded(_))
    });
}

#[then("the first thing it recorded is a player being updated")]
fn the_first_thing_it_recorded_is_a_player_being_updated(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerUpdated(_))
    });
}

#[then("the first thing it recorded is a player being archived")]
fn the_first_thing_it_recorded_is_a_player_being_archived(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerArchived(_))
    });
}

#[then("the first thing it recorded is a player being restored")]
fn the_first_thing_it_recorded_is_a_player_being_restored(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerRestored(_))
    });
}

#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerMoved(_))
    });
}

#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_it_recorded_is_the_players_being_spaced_out(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayersSpacedOut(_))
    });
}

#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TournamentPlayerMoved(_))),
        "{recorded:?}"
    );
}

#[then("the tournament has no players")]
fn the_tournament_has_no_players(world: &mut Tournaments) {
    assert!(world.tournament().players().is_empty());
}

#[then(expr = "the tournament has the player {string}")]
fn the_tournament_has_the_player(world: &mut Tournaments, name: String) {
    player_named(world.tournament(), &name);
}

#[then(expr = "the tournament has no player {string}")]
fn the_tournament_has_no_player(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .players()
            .iter()
            .all(|player| player.name().as_str() != name)
    );
}

#[then(expr = "the tournament's player {string} is known by {string}")]
fn the_tournaments_player_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(player_named(world.tournament(), &name).id().value(), id);
}

#[then(expr = "the tournament's player {string} represents {string}")]
fn the_tournaments_player_represents(world: &mut Tournaments, name: String, representing: String) {
    assert_eq!(
        player_named(world.tournament(), &name).representing(),
        Some(representing.as_str())
    );
}

#[then(expr = "the tournament's player {string} flies the flag {string}")]
fn the_tournaments_player_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

#[then(expr = "the tournament's player {string} has the world ranking name {string}")]
fn the_tournaments_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    known: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

#[then(expr = "the tournament's player {string} has the handicap {string}")]
fn the_tournaments_player_has_the_handicap(
    world: &mut Tournaments,
    name: String,
    handicap: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name).handicap(),
        Some(handicap.as_str())
    );
}

#[then(expr = "the tournament's player {string} has the slug {string}")]
fn the_tournaments_player_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(
        player_named(world.tournament(), &name).slug().as_str(),
        slug
    );
}

#[then(expr = "the tournament's player {string} has the order {int}")]
fn the_tournaments_player_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(player_named(world.tournament(), &name).order(), order);
}

#[then(regex = r#"^the tournament's player "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_player_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        player_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

fn nth_player_is(world: &Tournaments, index: usize, name: &str) {
    let players = world.tournament().players();
    assert_eq!(
        players.get(index).map(|player| player.name().as_str()),
        Some(name)
    );
}

#[then(expr = "the tournament's first player is {string}")]
fn the_tournaments_first_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 0, &name);
}

#[then(expr = "the tournament's second player is {string}")]
fn the_tournaments_second_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 1, &name);
}

#[then(expr = "the tournament's third player is {string}")]
fn the_tournaments_third_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 2, &name);
}

// Competitions ---------------------------------------------------------------------

// What a scenario says a competition is to be added as, or updated to, each as the feature
// writes it. What it leaves unsaid is left out. The rules are nothing until the scenario says
// one thing of them, which is not the same as saying nothing of any: a losers knockout is
// played and counted as the knockout it takes losers from unless it is said otherwise.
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
}

fn position_of(ordinal: &str) -> usize {
    ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == ordinal)
        .unwrap_or_else(|| panic!("no such ordinal as {ordinal}"))
}

fn competition_named(tournament: &Tournament, name: &str) -> CompetitionInTournament {
    tournament
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.name().as_str() == name)
        .unwrap_or_else(|| panic!("the tournament has no competition {name}"))
        .clone()
}

fn competition_id(written: &str) -> CompetitionId {
    CompetitionId::read(written).expect("a competition id")
}

fn name_of(name: &str) -> Result<CompetitionName, String> {
    CompetitionName::from(name).map_err(code_of)
}

fn best_of_of(games: f64) -> Result<BestOf, String> {
    BestOf::from(games).map_err(code_of)
}

// The draw a scenario gave, or `otherwise` when it gave none. A draw given its places and not
// its rounds has every round the best of 1.
fn draw_of(
    said: &CompetitionSaid,
    otherwise: Option<KnockoutDraw>,
) -> Result<KnockoutDraw, String> {
    let Some(places) = said.draw_places else {
        return Ok(otherwise
            .unwrap_or_else(|| KnockoutDraw::from(4.0, &[1.0, 1.0]).expect("the usual draw")));
    };
    let rounds: Vec<f64> = if said.draw_rounds.is_empty() {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        (0..places.log2() as usize).map(|_| 1.0).collect()
    } else {
        said.draw_rounds
            .iter()
            .map(|each| each.unwrap_or(f64::NAN))
            .collect()
    };
    KnockoutDraw::from(places, &rounds).map_err(|refusal| refusal.code().to_owned())
}

fn rules_said(said: &mut CompetitionSaid) -> &mut CompetitionRulesSaid {
    said.rules.get_or_insert_with(CompetitionRulesSaid::default)
}

fn hoops(written: &str) -> f64 {
    written.parse().expect("a number of hoops")
}

impl Tournaments {
    fn competition_named(&mut self, name: &str) -> CompetitionInTournament {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        competition_named(&tournament, name)
    }
}

// The block, knockout or Swiss the scenario has said a competition is to be, added as the
// tournament would add it, for what the stream holds already or for what is asked.
fn add_competition(
    kind: &str,
    name: &str,
    tournament: &mut Tournament,
    by: &Asker,
    at: ReadOnlyDate,
    said: &CompetitionSaid,
) -> Result<(), String> {
    let id = said
        .id
        .as_deref()
        .map_or_else(CompetitionId::mint, competition_id);
    let name = name_of(name)?;
    let rules = said.rules.as_ref();
    match kind {
        "block" => {
            let tie_break = said
                .tie_break
                .as_deref()
                .map(|code| TieBreak::from(code).map_err(code_of))
                .transpose()?;
            tournament.add_block(
                &id,
                &name,
                best_of_of(said.best_of.unwrap_or(1.0))?,
                Rounds::from(said.rounds.unwrap_or(1.0)).map_err(code_of)?,
                rules,
                tie_break,
                by,
                at,
            )
        }
        "knockout" => tournament.add_knockout(&id, &name, &draw_of(said, None)?, rules, by, at),
        _ => tournament.add_swiss(
            &id,
            &name,
            best_of_of(said.best_of.unwrap_or(1.0))?,
            rules,
            by,
            at,
        ),
    }
    .map_err(|refusal| code(&refusal))
}

#[given(expr = "the competition id {string}")]
fn the_competition_id(world: &mut Tournaments, id: String) {
    world.competition.id = Some(id);
}

#[given(regex = r"^the (?:block|Swiss) is to be the best of (\d+)$")]
fn the_competition_is_to_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.competition.best_of = Some(games);
}

#[given(expr = "the block is to go by the tie break {string}")]
fn the_block_is_to_go_by_the_tie_break(world: &mut Tournaments, code: String) {
    world.competition.tie_break = Some(code);
}

#[given(expr = "the block is to be played in {int} rounds")]
fn the_block_is_to_be_played_in_rounds(world: &mut Tournaments, rounds: f64) {
    world.competition.rounds = Some(rounds);
}

#[given(expr = "the knockout is to have a draw of {int} places")]
fn the_knockout_is_to_have_a_draw_of_places(world: &mut Tournaments, places: f64) {
    world.competition.draw_places = Some(places);
}

#[given(expr = "the update gives the knockout a draw of {int} places")]
fn the_update_gives_the_knockout_a_draw_of_places(world: &mut Tournaments, places: f64) {
    world.competition_update.draw_places = Some(places);
}

fn set_round(said: &mut CompetitionSaid, ordinal: &str, games: f64) {
    let at = position_of(ordinal);
    if said.draw_rounds.len() <= at {
        said.draw_rounds.resize(at + 1, None);
    }
    said.draw_rounds[at] = Some(games);
}

#[given(expr = "its {word} round is to be the best of {int}")]
fn its_round_is_to_be_the_best_of(world: &mut Tournaments, ordinal: String, games: f64) {
    // Said of the draw the scenario is giving a knockout, adding or updating it.
    set_round(&mut world.competition, &ordinal, games);
    set_round(&mut world.competition_update, &ordinal, games);
}

#[given("the competition is to be played under handicap")]
fn the_competition_is_to_be_played_under_handicap(world: &mut Tournaments) {
    rules_said(&mut world.competition).handicap = Some(true);
}

#[given("the competition is to allow drawn results")]
fn the_competition_is_to_allow_drawn_results(world: &mut Tournaments) {
    rules_said(&mut world.competition).draws_allowed = Some(true);
}

#[given(regex = r"^the competition is said (not )?to count towards the world rankings$")]
fn the_competition_is_said_to_count_towards_the_world_rankings(
    world: &mut Tournaments,
    not: String,
) {
    rules_said(&mut world.competition).world_rankings = Some(not.is_empty());
}

#[given("the competition is said to be Advantage")]
fn the_competition_is_said_to_be_advantage(world: &mut Tournaments) {
    rules_said(&mut world.competition).advantage = Some(true);
}

#[given(regex = r"^the competition is said to have a maximum of (-?\d+(?:\.\d+)?) hoops$")]
fn the_competition_is_said_to_have_a_maximum_of_hoops(world: &mut Tournaments, most: String) {
    rules_said(&mut world.competition).maximum_hoops = Maybe::Value(hoops(&most));
}

#[given("the competition is said to have no maximum number of hoops")]
fn the_competition_is_said_to_have_no_maximum_number_of_hoops(world: &mut Tournaments) {
    rules_said(&mut world.competition).maximum_hoops = Maybe::Null;
}

#[given("nothing is said of how the competition is played and counted")]
fn nothing_is_said_of_how_the_competition_is_played_and_counted(world: &mut Tournaments) {
    world.competition.rules = None;
}

// What an update says -----------------------------------------------------------------

#[given(expr = "the update calls the competition {string}")]
fn the_update_calls_the_competition(world: &mut Tournaments, name: String) {
    world.competition_update.name = Some(name);
}

#[given(expr = "the update makes the competition the best of {int}")]
fn the_update_makes_the_competition_the_best_of(world: &mut Tournaments, games: f64) {
    world.competition_update.best_of = Some(games);
}

#[given(expr = "the update makes the competition played in {int} rounds")]
fn the_update_makes_the_competition_played_in_rounds(world: &mut Tournaments, rounds: f64) {
    world.competition_update.rounds = Some(rounds);
}

#[given(expr = "the update makes the block go by the tie break {string}")]
fn the_update_makes_the_block_go_by_the_tie_break(world: &mut Tournaments, code: String) {
    world.competition_update.tie_break = Some(code);
}

#[given("the update plays the competition under handicap")]
fn the_update_plays_the_competition_under_handicap(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).handicap = Some(true);
}

#[given("the update allows drawn results in the competition")]
fn the_update_allows_drawn_results_in_the_competition(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).draws_allowed = Some(true);
}

#[given("the update says the competition counts towards the world rankings")]
fn the_update_says_the_competition_counts_towards_the_world_rankings(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).world_rankings = Some(true);
}

#[given(regex = r"^the update says the competition is (not )?Advantage$")]
fn the_update_says_the_competition_is_advantage(world: &mut Tournaments, not: String) {
    rules_said(&mut world.competition_update).advantage = Some(not.is_empty());
}

#[given(regex = r"^the update says the competition has a maximum of (-?\d+(?:\.\d+)?) hoops$")]
fn the_update_says_the_competition_has_a_maximum_of_hoops(world: &mut Tournaments, most: String) {
    rules_said(&mut world.competition_update).maximum_hoops = Maybe::Value(hoops(&most));
}

#[given("the update moves a player who has games")]
fn the_update_moves_a_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = true;
}

#[given("the update moves no player who has games")]
fn the_update_moves_no_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = false;
}

#[given(expr = "the knockout {string} has games")]
fn the_knockout_has_games(world: &mut Tournaments, name: String) {
    world.competitions_with_games.insert(name);
}

#[given(expr = "the competition {string} has a game kept")]
fn the_competition_has_a_game_kept(world: &mut Tournaments, name: String) {
    world.competitions_with_games_kept.insert(name);
}

#[given(expr = "the knockout {string} has a decided match in its {word} round")]
fn the_knockout_has_a_decided_match_in_its_round(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
) {
    world
        .rounds_with_decided_match
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}

#[given(expr = "the knockout {string} has a game in its {word} round")]
fn the_knockout_has_a_game_in_its_round(world: &mut Tournaments, name: String, ordinal: String) {
    world
        .rounds_with_games
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}

// What happened to the stream's competitions -----------------------------------------------

#[given(regex = r#"^the (block|knockout|Swiss) "([^"]*)" was added to it$"#)]
fn the_competition_was_added_to_it(world: &mut Tournaments, kind: String, name: String) {
    let said = std::mem::take(&mut world.competition);
    world.happened(|tournament, by, at| add_competition(&kind, &name, tournament, by, at, &said));
}

#[given(
    regex = r#"^the losers knockout "([^"]*)" (?:was )?added for the losers of the (\w+) round of "([^"]*)"$"#
)]
fn the_losers_knockout_was_added(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    let source = world.competition_named(&from).reference.id().clone();
    let name = name_of(&name).expect("a name");
    world.happened(|tournament, by, at| {
        tournament
            .add_losers_knockout(
                &CompetitionId::mint(),
                &name,
                &source,
                position_of(&ordinal) as f64,
                None,
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the competition {string} was archived")]
fn the_competition_was_archived(world: &mut Tournaments, name: String) {
    let id = world.competition_named(&name).reference.id().clone();
    let played = played_of(world, &name);
    world.happened(|tournament, by, at| {
        tournament
            .archive_competition(&id, &played, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the competition {string} was restored")]
fn the_competition_was_restored(world: &mut Tournaments, name: String) {
    let id = world.competition_named(&name).reference.id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .restore_competition(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the knockout {string} was updated to be called {string}")]
fn the_knockout_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_named(&name);
    let draw = match &found.shape {
        CompetitionShape::Knockout { draw, .. } => draw.clone(),
        other => panic!("{name} is {other:?}"),
    };
    let called = name_of(&called).expect("a name");
    world.happened(|tournament, by, at| {
        tournament
            .update_knockout(
                found.reference.id(),
                &called,
                &draw,
                false,
                &KnockoutRoundsPlayed::default(),
                false,
                None,
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the Swiss {string} was updated to be called {string}")]
fn the_swiss_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_named(&name);
    let best_of = match &found.shape {
        CompetitionShape::Swiss { best_of } => *best_of,
        other => panic!("{name} is {other:?}"),
    };
    let called = name_of(&called).expect("a name");
    world.happened(|tournament, by, at| {
        tournament
            .update_swiss(found.reference.id(), &called, best_of, false, None, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the block {string} was updated to be called {string}")]
fn the_block_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_named(&name);
    let called = name_of(&called).expect("a name");
    let (best_of, rounds) = match found.shape {
        CompetitionShape::Block {
            best_of, rounds, ..
        } => (best_of, rounds),
        _ => (
            best_of_of(1.0).expect("a best-of"),
            Rounds::from(1.0).expect("rounds"),
        ),
    };
    let rounds = world
        .competition_update
        .rounds
        .map_or(rounds, |said| Rounds::from(said).expect("rounds"));
    world.happened(|tournament, by, at| {
        tournament
            .update_block(
                found.reference.id(),
                &called,
                best_of,
                rounds,
                false,
                None,
                None,
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the block {string} was updated")]
fn the_block_was_updated(world: &mut Tournaments, name: String) {
    let found = world.competition_named(&name);
    let (best_of, rounds) = match found.shape {
        CompetitionShape::Block {
            best_of, rounds, ..
        } => (best_of, rounds),
        _ => (
            best_of_of(1.0).expect("a best-of"),
            Rounds::from(1.0).expect("rounds"),
        ),
    };
    let rounds = world
        .competition_update
        .rounds
        .map_or(rounds, |said| Rounds::from(said).expect("rounds"));
    let tie_break = world
        .competition_update
        .tie_break
        .as_deref()
        .map(|code| TieBreak::from(code).expect("a tie break"));
    let called = found.reference.name().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_block(
                found.reference.id(),
                &called,
                best_of,
                rounds,
                false,
                None,
                tie_break,
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

// Kept as nothing asked of the tournament would have kept it.
fn kept_competition_event(world: &Tournaments) -> (String, String) {
    (world.creator().to_string(), world.at().to_iso_string())
}

#[given(expr = "the competition {string} was moved to the order {int}")]
fn the_competition_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let id = world.competition_named(&name).reference.id().to_string();
    let (by, at) = kept_competition_event(world);
    world.push_kept(Event::CompetitionMoved(CompetitionMoved {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        order: Number::from(order),
    }));
}

#[given("the competitions were spaced out")]
fn the_competitions_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let competition_ids = tournament
        .competitions()
        .iter()
        .map(|competition| competition.reference.id().to_string())
        .collect();
    let (by, at) = kept_competition_event(world);
    world.push_kept(Event::CompetitionsSpacedOut(CompetitionsSpacedOut {
        created_by: by,
        occurred_at: at,
        competition_ids,
    }));
}

// The event as it was kept before archiving renamed what it archived.
#[given(expr = "the competition {string} was archived before archiving renamed it")]
fn the_competition_was_archived_before_archiving_renamed_it(world: &mut Tournaments, name: String) {
    let id = world.competition_named(&name).reference.id().to_string();
    let (by, at) = kept_competition_event(world);
    world.push_kept(Event::CompetitionArchived(CompetitionArchived {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        name: None,
        // Past every order the tournament has, as archiving puts it.
        order: Number::from(1_000_000),
    }));
}

// Competitions with every slug from `from` to `to`, each with a name of its own that makes none
// of them, so that the next competition is refused each of those slugs and nothing else. They
// are recorded as they would have been had the tournament given them those slugs, since no name
// it could be given would make them all.
#[given(expr = "a competition was added to it with every slug from {string} to {string}")]
fn a_competition_was_added_to_it_with_every_slug(
    world: &mut Tournaments,
    from: String,
    to: String,
) {
    let (stem, last) = to.rsplit_once('-').expect("a numbered slug");
    assert_eq!(stem, from, "{to} is not {from} numbered");
    let count: usize = last.parse().expect("digits");
    let slugs: Vec<String> = std::iter::once(from.clone())
        .chain((1..=count).map(|number| format!("{from}-{number:02}")))
        .collect();
    let (by, at) = kept_competition_event(world);
    for (index, slug) in slugs.into_iter().enumerate() {
        world.push_kept(Event::BlockAdded(BlockAdded {
            created_by: by.clone(),
            occurred_at: at.clone(),
            competition_id: CompetitionId::mint().to_string(),
            name: format!("Taken {}", index + 1),
            slug,
            order: Number::from((index as i64 + 1) * 10_000),
            best_of: Number::from(1),
            rounds: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: true,
            tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
            // Not said, so the usual for its sport, as the slugs are all that matters.
            maximum_hoops: Maybe::Absent,
            advantage: None,
        }));
    }
}

// Competitions added by the events kept before Advantage could be said, which say nothing of it.
// No request to the tournament records one of these, so the events are made as they were kept.
#[given(
    regex = r#"^the (block|knockout|Swiss) "([^"]*)" was added to it by an event that says nothing of Advantage$"#
)]
fn the_competition_was_added_by_an_event_that_says_nothing_of_advantage(
    world: &mut Tournaments,
    kind: String,
    name: String,
) {
    let (by, at) = kept_competition_event(world);
    let (id, slug, order) = (
        CompetitionId::mint().to_string(),
        "competition-a".to_owned(),
        Number::from(10_000),
    );
    let event = match kind.as_str() {
        "block" => Event::BlockAdded(BlockAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            order,
            best_of: Number::from(1),
            rounds: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
        "knockout" => Event::KnockoutAdded(KnockoutAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            losers_of_competition_id: None,
            order,
            places: Number::from(4),
            losers_of_round: None,
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            rounds: vec![Number::from(1), Number::from(1)],
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
        _ => Event::SwissAdded(SwissAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            order,
            best_of: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
    };
    world.push_kept(event);
}

#[given(expr = "the block {string} was kept as added as {string}")]
fn the_block_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = kept_competition_event(world);
    world.push_kept(Event::BlockAdded(BlockAdded {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        name,
        slug: "a-competition".to_owned(),
        order: Number::from(50_000),
        best_of: Number::from(1),
        rounds: Number::from(1),
        handicap: false,
        draws_allowed: false,
        world_rankings: true,
        tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
        maximum_hoops: Maybe::Absent,
        advantage: None,
    }));
}

// What was kept, written over after the fact, said of a competition's events.
#[given(regex = r#"^the last thing kept has the competition's ([a-z ]+) "([^"]*)"$"#)]
fn the_last_thing_kept_has_the_competitions(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || {
        let written: f64 = kept.parse().expect("a number");
        #[allow(clippy::cast_possible_truncation)]
        if written.fract() == 0.0 {
            Number::from(written as i64)
        } else {
            Number::from_f64(written).expect("a number")
        }
    };
    match (last, thing.as_str()) {
        (Event::BlockAdded(event), "id") => event.competition_id = kept,
        (Event::BlockAdded(event), "name") => event.name = kept,
        (Event::BlockAdded(event), "slug") => event.slug = kept,
        (Event::BlockAdded(event), "order") => event.order = number(),
        (Event::BlockAdded(event), "best of") => event.best_of = number(),
        (Event::BlockAdded(event), "rounds") => event.rounds = number(),
        (Event::BlockAdded(event), "tie break") => event.tie_break = kept,
        (Event::BlockAdded(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutAdded(event), "places") => event.places = number(),
        (Event::KnockoutAdded(event), "name") => event.name = kept,
        (Event::KnockoutAdded(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutAdded(event), "losers of competition") => {
            event.losers_of_competition_id = Some(kept)
        }
        (Event::SwissAdded(event), "best of") => event.best_of = number(),
        (Event::SwissAdded(event), "name") => event.name = kept,
        (Event::SwissAdded(event), "moment") => event.occurred_at = kept,
        (Event::BlockUpdated(event), "name") => event.name = kept,
        (Event::BlockUpdated(event), "best of") => event.best_of = number(),
        (Event::BlockUpdated(event), "rounds") => event.rounds = number(),
        (Event::BlockUpdated(event), "tie break") => event.tie_break = kept,
        (Event::BlockUpdated(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutUpdated(event), "moment") => event.occurred_at = kept,
        (Event::SwissUpdated(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionsSpacedOut(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionArchived(event), "order") => event.order = number(),
        (Event::CompetitionArchived(event), "name") => event.name = Some(kept),
        (Event::CompetitionArchived(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionRestored(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionMoved(event), "order") => event.order = number(),
        (Event::CompetitionMoved(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

#[given("the last thing kept is of a competition the tournament does not have")]
fn the_last_thing_kept_is_of_a_competition_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = CompetitionId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::BlockUpdated(event) => event.competition_id = nobody,
        Event::KnockoutUpdated(event) => event.competition_id = nobody,
        Event::SwissUpdated(event) => event.competition_id = nobody,
        Event::CompetitionArchived(event) => event.competition_id = nobody,
        Event::CompetitionRestored(event) => event.competition_id = nobody,
        Event::CompetitionMoved(event) => event.competition_id = nobody,
        Event::CompetitionsSpacedOut(event) => event.competition_ids[0] = nobody,
        other => panic!("not what is kept of a competition: {other:?}"),
    }
    world.kept = Some(stream);
}

// What it is asked of a competition -----------------------------------------------------------

#[when(regex = r#"^the (block|knockout|Swiss) "([^"]*)" is added$"#)]
fn the_competition_is_added(world: &mut Tournaments, kind: String, name: String) {
    let said = std::mem::take(&mut world.competition);
    world.ask(|tournament, by, at| add_competition(&kind, &name, tournament, by, at, &said));
}

#[when(
    regex = r#"^the losers knockout "([^"]*)" is added for the losers of the (\w+) round of "([^"]*)"$"#
)]
fn the_losers_knockout_is_added(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    losers_knockout_added(world, name, from, position_of(&ordinal) as f64);
}

#[when(
    regex = r#"^the losers knockout "([^"]*)" is added for the losers of round "(-?[0-9]+(?:\.[0-9]+)?)" of "([^"]*)"$"#
)]
fn the_losers_knockout_is_added_for_round(
    world: &mut Tournaments,
    name: String,
    round: String,
    from: String,
) {
    losers_knockout_added(world, name, from, round.parse().expect("a number"));
}

// A losers knockout asked of the tournament, taking the losers of the round `round` of the
// knockout named `from`.
fn losers_knockout_added(world: &mut Tournaments, name: String, from: String, round: f64) {
    // A competition the tournament does not have is found by a name it has none of, and so by
    // an id it has none of.
    let source = world
        .tournament()
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.name().as_str() == from)
        .map_or_else(CompetitionId::mint, |found| found.reference.id().clone());
    let said = world.competition.rules.clone();
    world.ask(|tournament, by, at| {
        let name = name_of(&name)?;
        tournament
            .add_losers_knockout(
                &CompetitionId::mint(),
                &name,
                &source,
                round,
                said.as_ref(),
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

fn rules_update(world: &Tournaments) -> Option<CompetitionRulesSaid> {
    world.competition_update.rules.clone()
}

// The name and best-of the scenario's update says, and otherwise what `found` already is.
fn name_and_best_of(
    world: &Tournaments,
    found: Option<&CompetitionInTournament>,
) -> Result<(CompetitionName, BestOf), String> {
    let said = &world.competition_update;
    let best_of = match found.map(|found| &found.shape) {
        Some(CompetitionShape::Block { best_of, .. } | CompetitionShape::Swiss { best_of }) => {
            best_of.count() as f64
        }
        _ => 1.0,
    };
    let name = said
        .name
        .clone()
        .or_else(|| found.map(|found| found.reference.name().to_string()))
        .unwrap_or_else(|| "Block A".to_owned());
    Ok((
        name_of(&name)?,
        best_of_of(said.best_of.unwrap_or(best_of))?,
    ))
}

fn rounds_of(
    world: &Tournaments,
    found: Option<&CompetitionInTournament>,
) -> Result<Rounds, String> {
    match world.competition_update.rounds {
        Some(said) => Rounds::from(said).map_err(code_of),
        None => Ok(match found.map(|found| &found.shape) {
            Some(CompetitionShape::Block { rounds, .. }) => *rounds,
            _ => Rounds::from(1.0).map_err(code_of)?,
        }),
    }
}

fn update_block(
    world: &mut Tournaments,
    found: Option<CompetitionInTournament>,
    id: CompetitionId,
    key: &str,
) {
    let has_games = world.competitions_with_games_kept.contains(key);
    let rules = rules_update(world);
    let tie_break = world
        .competition_update
        .tie_break
        .as_deref()
        .map(|code| TieBreak::from(code).map_err(code_of));
    let details = name_and_best_of(world, found.as_ref())
        .and_then(|(name, best_of)| Ok((name, best_of, rounds_of(world, found.as_ref())?)));
    world.ask(|tournament, by, at| {
        let (name, best_of, rounds) = details?;
        let tie_break = tie_break.transpose()?;
        tournament
            .update_block(
                &id,
                &name,
                best_of,
                rounds,
                has_games,
                rules.as_ref(),
                tie_break,
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

fn found_or_new(
    world: &Tournaments,
    name: &str,
) -> (Option<CompetitionInTournament>, CompetitionId) {
    let found = world
        .tournament()
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.name().as_str() == name)
        .cloned();
    let id = found
        .as_ref()
        .map_or_else(CompetitionId::mint, |found| found.reference.id().clone());
    (found, id)
}

#[when(expr = "the block {string} is updated")]
fn the_block_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let id = found.reference.id().clone();
    update_block(world, Some(found), id, &name);
}

#[when(expr = "the block {string} is updated by its id")]
fn the_block_is_updated_by_its_id(world: &mut Tournaments, id: String) {
    update_block(world, None, competition_id(&id), &id);
}

#[when(expr = "the knockout {string} is updated")]
fn the_knockout_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let id = found.reference.id().clone();
    let said = world.competition_update.clone();
    let was = match &found.shape {
        CompetitionShape::Knockout { draw, .. } => Some(draw.clone()),
        _ => None,
    };
    let called = said
        .name
        .clone()
        .unwrap_or_else(|| found.reference.name().to_string());
    let moves =
        world.competitions_with_games.contains(&name) && world.update_moves_a_player_with_games;
    let played = KnockoutRoundsPlayed {
        rounds_with_decided_match: world
            .rounds_with_decided_match
            .get(&name)
            .cloned()
            .unwrap_or_default(),
        rounds_with_games: world
            .rounds_with_games
            .get(&name)
            .cloned()
            .unwrap_or_default(),
    };
    let has_games = world.competitions_with_games_kept.contains(&name);
    world.ask(|tournament, by, at| {
        let draw = draw_of(&said, was)?;
        let called = name_of(&called)?;
        tournament
            .update_knockout(
                &id,
                &called,
                &draw,
                moves,
                &played,
                has_games,
                said.rules.as_ref(),
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the Swiss {string} is updated")]
fn the_swiss_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let id = found.reference.id().clone();
    let has_games = world.competitions_with_games_kept.contains(&name);
    let rules = rules_update(world);
    let details = name_and_best_of(world, Some(&found));
    world.ask(|tournament, by, at| {
        let (called, best_of) = details?;
        tournament
            .update_swiss(&id, &called, best_of, has_games, rules.as_ref(), by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the competition {string} is archived")]
fn the_competition_is_archived(world: &mut Tournaments, name: String) {
    let (_, id) = found_or_new(world, &name);
    let played = played_of(world, &name);
    world.ask(|tournament, by, at| {
        tournament
            .archive_competition(&id, &played, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the competition {string} is archived by its id")]
fn the_competition_is_archived_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .archive_competition(&id, &TestPlayed::default(), by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the competition {string} is restored")]
fn the_competition_is_restored(world: &mut Tournaments, name: String) {
    let (_, id) = found_or_new(world, &name);
    world.ask(|tournament, by, at| {
        tournament
            .restore_competition(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the competition {string} is restored by its id")]
fn the_competition_is_restored_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .restore_competition(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(regex = r#"^the competition "([^"]*)" is moved (up|down)$"#)]
fn the_competition_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let (_, id) = found_or_new(world, &name);
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    world.ask(|tournament, by, at| {
        tournament
            .move_competition(&id, direction, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the competition {string} is moved up by its id")]
fn the_competition_is_moved_up_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .move_competition(&id, Direction::Up, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

// What it recorded, and what the competitions are ------------------------------------------------

macro_rules! first_recorded {
    ($($text:literal => $function:ident, $kind:ident;)+) => {$(
        #[then($text)]
        fn $function(world: &mut Tournaments) {
            first_recorded_is(world, |event| matches!(event, Event::$kind(_)));
        }
    )+};
}

first_recorded! {
    "the first thing it recorded is a block being added" => the_first_thing_it_recorded_is_block_added, BlockAdded;
    "the first thing it recorded is a block being updated" => the_first_thing_it_recorded_is_block_updated, BlockUpdated;
    "the first thing it recorded is a knockout being added" => the_first_thing_it_recorded_is_knockout_added, KnockoutAdded;
    "the first thing it recorded is a knockout being updated" => the_first_thing_it_recorded_is_knockout_updated, KnockoutUpdated;
    "the first thing it recorded is a Swiss being added" => the_first_thing_it_recorded_is_swiss_added, SwissAdded;
    "the first thing it recorded is a Swiss being updated" => the_first_thing_it_recorded_is_swiss_updated, SwissUpdated;
    "the first thing it recorded is a competition being archived" => the_first_thing_it_recorded_is_competition_archived, CompetitionArchived;
    "the first thing it recorded is a competition being restored" => the_first_thing_it_recorded_is_competition_restored, CompetitionRestored;
    "the first thing it recorded is a competition being moved" => the_first_thing_it_recorded_is_competition_moved, CompetitionMoved;
    "the first thing it recorded is the competitions being spaced out" => the_first_thing_it_recorded_is_competitions_spaced_out, CompetitionsSpacedOut;
    "the first thing it recorded is a test being added" => the_first_thing_it_recorded_is_test_added, TestAdded;
    "the first thing it recorded is a test being updated" => the_first_thing_it_recorded_is_test_updated, TestUpdated;
}

#[then("the second thing it recorded is a competition being moved")]
fn the_second_thing_it_recorded_is_a_competition_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::CompetitionMoved(_))),
        "{recorded:?}"
    );
}

#[then("the tournament has no competitions")]
fn the_tournament_has_no_competitions(world: &mut Tournaments) {
    assert!(world.tournament().competitions().is_empty());
}

#[then(expr = "the tournament has the competition {string}")]
fn the_tournament_has_the_competition(world: &mut Tournaments, name: String) {
    competition_named(world.tournament(), &name);
}

#[then(expr = "the tournament does not have the competition {string}")]
fn the_tournament_does_not_have_the_competition(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .competitions()
            .iter()
            .all(|competition| competition.reference.name().as_str() != name)
    );
}

fn nth_competition_is(world: &Tournaments, index: usize, name: &str) {
    let competitions = world.tournament().competitions();
    assert_eq!(
        competitions
            .get(index)
            .map(|competition| competition.reference.name().as_str()),
        Some(name)
    );
}

#[then(expr = "the tournament's first competition is {string}")]
fn the_tournaments_first_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 0, &name);
}

#[then(expr = "the tournament's second competition is {string}")]
fn the_tournaments_second_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 1, &name);
}

#[then(expr = "the tournament's third competition is {string}")]
fn the_tournaments_third_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 2, &name);
}

#[then(expr = "the tournament's competition {string} has the slug {string}")]
fn the_tournaments_competition_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .slug()
            .as_str(),
        slug
    );
}

#[then(expr = "the tournament's competition {string} has the order {int}")]
fn the_tournaments_competition_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .order(),
        order
    );
}

#[then(expr = "the tournament's competition {string} is known by {string}")]
fn the_tournaments_competition_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .id()
            .value(),
        id
    );
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_competition_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .archived(),
        not.is_empty()
    );
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is an? (block|knockout|Swiss|test)$"#)]
fn the_tournaments_competition_is_a(world: &mut Tournaments, name: String, kind: String) {
    let found = competition_named(world.tournament(), &name);
    let is = matches!(
        (&found.shape, kind.as_str()),
        (CompetitionShape::Block { .. }, "block")
            | (CompetitionShape::Knockout { .. }, "knockout")
            | (CompetitionShape::Swiss { .. }, "Swiss")
            | (CompetitionShape::Test { .. }, "test")
    );
    assert!(is, "{name} is {:?}", found.shape);
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is the best of (\d+)$"#)]
fn the_tournaments_competition_is_the_best_of(world: &mut Tournaments, name: String, games: u64) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { best_of, .. } | CompetitionShape::Swiss { best_of } => {
            assert_eq!(best_of.count(), games);
        }
        other => panic!("{name} is {other:?}"),
    }
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is played in (\d+) rounds?$"#)]
fn the_tournaments_competition_is_played_in_rounds(
    world: &mut Tournaments,
    name: String,
    rounds: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { rounds: played, .. } => assert_eq!(played.count(), rounds),
        other => panic!("{name} is {other:?}"),
    }
}

#[then(expr = "the tournament's competition {string} goes by the tie break {string}")]
fn the_tournaments_competition_goes_by_the_tie_break(
    world: &mut Tournaments,
    name: String,
    code: String,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { tie_break, .. } => assert_eq!(tie_break.code(), code),
        other => panic!("{name} is {other:?}"),
    }
}

#[then(expr = "the tournament's competition {string} has a draw of {int} places")]
fn the_tournaments_competition_has_a_draw_of_places(
    world: &mut Tournaments,
    name: String,
    places: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { draw, .. } => assert_eq!(draw.places(), places),
        other => panic!("{name} is {other:?}"),
    }
}

#[then(regex = r#"^the tournament's competition "([^"]*)" has its (\w+) round the best of (\d+)$"#)]
fn the_tournaments_competition_has_its_round_the_best_of(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    games: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { draw, .. } => {
            assert_eq!(
                draw.rounds()
                    .get(position_of(&ordinal))
                    .map(|round| round.count()),
                Some(games)
            );
        }
        other => panic!("{name} is {other:?}"),
    }
}

#[then(
    expr = "the tournament's competition {string} takes the losers of the {word} round of {string}"
)]
fn the_tournaments_competition_takes_the_losers_of(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    let source = competition_named(world.tournament(), &from)
        .reference
        .id()
        .clone();
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout {
            losers_of: Some(taking),
            ..
        } => {
            assert_eq!(taking.competition_id, source);
            assert!((taking.round - position_of(&ordinal) as f64).abs() < f64::EPSILON);
        }
        other => panic!("{name} takes no losers: {other:?}"),
    }
}

#[then(expr = "the tournament's competition {string} takes the losers of nothing")]
fn the_tournaments_competition_takes_the_losers_of_nothing(world: &mut Tournaments, name: String) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { losers_of, .. } => assert!(losers_of.is_none()),
        other => panic!("{name} is {other:?}"),
    }
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?played under handicap$"#)]
fn the_tournaments_competition_is_played_under_handicap(
    world: &mut Tournaments,
    name: String,
    not: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name).rules.handicap,
        not.is_empty()
    );
}

#[then(regex = r#"^the tournament's competition "([^"]*)" (allows|does not allow) drawn results$"#)]
fn the_tournaments_competition_allows_drawn_results(
    world: &mut Tournaments,
    name: String,
    allows: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .draws_allowed,
        allows == "allows"
    );
}

#[then(
    regex = r#"^the tournament's competition "([^"]*)" (counts|does not count) towards the world rankings$"#
)]
fn the_tournaments_competition_counts_towards_the_world_rankings(
    world: &mut Tournaments,
    name: String,
    counts: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .world_rankings,
        counts == "counts"
    );
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?Advantage$"#)]
fn the_tournaments_competition_is_advantage(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        competition_named(world.tournament(), &name).rules.advantage,
        not.is_empty()
    );
}

#[then(
    regex = r#"^the tournament's competition "([^"]*)" has a maximum of (-?\d+(?:\.\d+)?) hoops$"#
)]
fn the_tournaments_competition_has_a_maximum_of_hoops(
    world: &mut Tournaments,
    name: String,
    most: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .maximum_hoops,
        Some(hoops(&most))
    );
}

#[then(expr = "the tournament's competition {string} has no maximum number of hoops")]
fn the_tournaments_competition_has_no_maximum_number_of_hoops(
    world: &mut Tournaments,
    name: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .maximum_hoops,
        None
    );
}

// Teams -------------------------------------------------------------------------------------

// What a scenario says a team is to be added as, or updated to, each as the feature writes it.
#[derive(Debug, Default, Clone)]
struct TeamSaid {
    id: Option<String>,
    name: Option<String>,
    short: Option<String>,
    flag: Option<String>,
}

// What a scenario says a team player is to be added as: its id, where it says one.
#[derive(Debug, Default, Clone)]
struct TeamPlayerSaid {
    id: Option<String>,
}

// A team's short name where a scenario does not say it: the first three letters of its name in
// capitals, so that a scenario about something else need not say it.
fn short_name_for(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

fn team_named(tournament: &Tournament, name: &str) -> Team {
    tournament
        .teams()
        .into_iter()
        .find(|team| team.name().to_string() == name)
        .cloned()
        .unwrap_or_else(|| panic!("the tournament has no team {name}"))
}

fn team_player_named(team: &Team, name: &str) -> TeamPlayer {
    team.players()
        .into_iter()
        .find(|player| player.name().to_string() == name)
        .cloned()
        .unwrap_or_else(|| panic!("the team has no player {name}"))
}

// The team that has a player of this name, for what is said of a player without the team.
fn team_having(tournament: &Tournament, name: &str) -> Team {
    tournament
        .teams()
        .into_iter()
        .find(|team| {
            team.players()
                .iter()
                .any(|player| player.name().to_string() == name)
        })
        .cloned()
        .unwrap_or_else(|| panic!("no team has a player {name}"))
}

// The team a name is for and its id, or a new id where there is none, so that what is asked of a
// team the tournament does not have is refused as it would be, not failed to be asked at all.
fn team_or_new(tournament: &Tournament, name: &str) -> (TeamId, Option<Team>) {
    match tournament
        .teams()
        .into_iter()
        .find(|team| team.name().to_string() == name)
        .cloned()
    {
        Some(team) => (team.id().clone(), Some(team)),
        None => (TeamId::mint(), None),
    }
}

// The world ranking name a team's player of that name has, if any.
fn team_player_wrn(team: Option<&Team>, name: &str) -> Option<String> {
    team.and_then(|team| {
        team.players()
            .into_iter()
            .find(|player| player.name().to_string() == name)
            .and_then(|player| player.world_ranking_name().map(ToString::to_string))
    })
}

fn team_player_or_new(team: Option<&Team>, name: &str) -> TeamPlayerId {
    team.and_then(|team| {
        team.players()
            .into_iter()
            .find(|player| player.name().to_string() == name)
            .map(|player| player.id().clone())
    })
    .unwrap_or_else(TeamPlayerId::mint)
}

// The team a written reference is: its id where it is one, or else the team of that name.
fn team_ref_of(tournament: &Tournament, written: &str) -> TeamId {
    TeamId::read(written).unwrap_or_else(|_| team_or_new(tournament, written).0)
}

fn team_id_of(written: &str) -> TeamId {
    TeamId::read(written).expect("a team id")
}

fn team_player_id_of(written: &str) -> TeamPlayerId {
    TeamPlayerId::read(written).expect("a team player id")
}

fn add_team_now(
    tournament: &mut Tournament,
    name: &str,
    said: &TeamSaid,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let id = said.id.as_deref().map_or_else(TeamId::mint, team_id_of);
    let short = said.short.clone().unwrap_or_else(|| short_name_for(name));
    tournament
        .add_team(
            &id,
            &TeamDetails {
                name,
                short_name: &short,
                flag: said.flag.as_deref(),
            },
            by,
            at,
        )
        .map_err(|refusal| code(&refusal))
}

// The team `team` said again with what the scenario's update changes, and otherwise what it is.
fn update_team_now(
    tournament: &mut Tournament,
    team: &Team,
    said: &TeamSaid,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let name = said.name.clone().unwrap_or_else(|| team.name().to_string());
    let short = said
        .short
        .clone()
        .unwrap_or_else(|| team.short_name().to_string());
    let flag = said
        .flag
        .clone()
        .or_else(|| team.flag().map(ToString::to_string));
    tournament
        .update_team(
            team.id(),
            &TeamDetails {
                name: &name,
                short_name: &short,
                flag: flag.as_deref(),
            },
            by,
            at,
        )
        .map_err(|refusal| code(&refusal))
}

fn add_team_player_now(
    tournament: &mut Tournament,
    team: &Team,
    name: &str,
    id: Option<&str>,
    world_ranking_name: Option<&str>,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let id = id.map_or_else(TeamPlayerId::mint, team_player_id_of);
    tournament
        .add_team_player(
            team.id(),
            &id,
            &TeamPlayerDetails {
                name,
                world_ranking_name,
            },
            by,
            at,
        )
        .map_err(|refusal| code(&refusal))
}

impl Tournaments {
    fn team_of(&mut self, name: &str) -> Team {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        team_named(&tournament, name)
    }

    fn kept_by(&self) -> (String, String) {
        (self.creator().to_string(), self.at().to_iso_string())
    }
}

#[given(expr = "the team is to be known for short as {string}")]
fn the_team_is_to_be_known_for_short_as(world: &mut Tournaments, short: String) {
    world.team.short = Some(short);
}

#[given(expr = "the team is to fly the flag {string}")]
fn the_team_is_to_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.team.flag = Some(flag);
}

#[given(expr = "the team id {string}")]
fn the_team_id(world: &mut Tournaments, id: String) {
    world.team.id = Some(id);
}

#[given(expr = "the team {string} was added to it")]
fn the_team_was_added_to_it(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team);
    world.happened(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

#[given(expr = "the team {string} was added to it as {string}")]
fn the_team_was_added_to_it_as(world: &mut Tournaments, name: String, id: String) {
    let mut said = std::mem::take(&mut world.team);
    said.id = Some(id);
    world.happened(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

// A team kept as adding it would not have made it: its order is given, and it is the last.
#[given(expr = "the team {string} was kept as added as {string}")]
fn the_team_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = world.kept_by();
    let short = short_name_for(&name);
    let slug = Slug::from_name(&short)
        .expect("a short name makes a slug")
        .to_string();
    world.push_kept(Event::TeamAdded(TeamAdded {
        created_by: by,
        occurred_at: at,
        team_id: id,
        name,
        short_name: short,
        flag: None,
        slug,
        order: Number::from(30_000),
    }));
}

#[given(expr = "the team {string} was archived")]
fn the_team_was_archived(world: &mut Tournaments, name: String) {
    world.happened(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .archive_team(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the team {string} was restored")]
fn the_team_was_restored(world: &mut Tournaments, name: String) {
    world.happened(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .restore_team(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the team {string} was moved to the order {int}")]
fn the_team_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let team = world.team_of(&name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamMoved(TeamMoved {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        order: Number::from(order),
    }));
}

#[given("the teams were spaced out")]
fn the_teams_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let mut all: Vec<Team> = tournament.teams().into_iter().cloned().collect();
    all.sort_by_key(Team::order);
    let team_ids = all.iter().map(|team| team.id().to_string()).collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamsSpacedOut(TeamsSpacedOut {
        created_by: by,
        occurred_at: at,
        team_ids,
    }));
}

#[given(expr = "the team {string} was updated to be called {string}")]
fn the_team_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let said = TeamSaid {
        name: Some(called),
        ..TeamSaid::default()
    };
    world.happened(|tournament, by, at| {
        let team = team_named(tournament, &name);
        update_team_now(tournament, &team, &said, by, at)
    });
}

// A team's update kept as nothing asked of the tournament would have kept it: its short name and
// flag are what it has.
#[given(expr = "the team {string} was kept as updated to be called {string}")]
fn the_team_was_kept_as_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    called: String,
) {
    let team = world.team_of(&name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamUpdated(TeamUpdated {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        name: called,
        short_name: team.short_name().to_string(),
        flag: team.flag().map(ToString::to_string),
    }));
}

#[given(expr = "the update calls the team {string}")]
fn the_update_calls_the_team(world: &mut Tournaments, name: String) {
    world.team_update.name = Some(name);
}

#[given(expr = "the update has the team known for short as {string}")]
fn the_update_has_the_team_known_for_short_as(world: &mut Tournaments, short: String) {
    world.team_update.short = Some(short);
}

#[given(expr = "the player {string} was added to the team {string}")]
fn the_player_was_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let wrn = world.player.world_ranking_name.clone();
    let team = world.team_of(&team);
    let by = world.by();
    let at = world.at();
    let tournament = world.rebuilt();
    let mut tournament = tournament.expect("a stream that makes a tournament");
    let made = add_team_player_now(&mut tournament, &team, &name, None, wrn.as_deref(), &by, at);
    made.expect("a team player that can be added");
    world.later.extend(tournament.hand_over());
}

#[given(expr = "the player {string} was added to the team {string} as {string}")]
fn the_player_was_added_to_the_team_as(
    world: &mut Tournaments,
    name: String,
    team: String,
    id: String,
) {
    let wrn = world.player.world_ranking_name.clone();
    world.happened(|tournament, by, at| {
        let team = team_named(tournament, &team);
        add_team_player_now(tournament, &team, &name, Some(&id), wrn.as_deref(), by, at)
    });
}

// A player kept as adding them to a team, which is as the old site keeps it: an order given, and
// a slug made from the name.
#[given(expr = "the player {string} was kept as added to the team {string}")]
fn the_player_was_kept_as_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let (by, at) = world.kept_by();
    let slug = Slug::from_name(&name)
        .expect("a name makes a slug")
        .to_string();
    world.push_kept(Event::TeamPlayerAdded(TeamPlayerAdded {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_id: TeamPlayerId::mint().to_string(),
        name,
        slug,
        world_ranking_name: None,
        order: Number::from(50_000),
    }));
}

#[given(expr = "the team player id {string}")]
fn the_team_player_id(world: &mut Tournaments, id: String) {
    world.team_player.id = Some(id);
}

#[given(expr = "the player {string} of the team {string} was archived")]
fn the_team_player_was_archived(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .archive_team_player(team.id(), player.id(), false, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} of the team {string} was restored")]
fn the_team_player_was_restored(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .restore_team_player(team.id(), player.id(), by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} of the team {string} has played games")]
fn the_team_player_has_played_games(world: &mut Tournaments, name: String, team: String) {
    world
        .team_players_with_games
        .insert(format!("{team}/{name}"));
}

#[given(expr = "the player {string} of the team {string} has played no games")]
fn the_team_player_has_played_no_games(world: &mut Tournaments, name: String, team: String) {
    world
        .team_players_with_games
        .remove(&format!("{team}/{name}"));
}

#[given(expr = "the player {string} of the team {string} was updated to be called {string}")]
fn the_team_player_was_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    team: String,
    called: String,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .update_team_player(
                team.id(),
                player.id(),
                &TeamPlayerDetails {
                    name: &called,
                    world_ranking_name: None,
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(
    expr = "the player {string} of the team {string} was updated to be known in the world rankings as {string}"
)]
fn the_team_player_was_updated_to_be_known_as(
    world: &mut Tournaments,
    name: String,
    team: String,
    known: String,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .update_team_player(
                team.id(),
                player.id(),
                &TeamPlayerDetails {
                    name: &name,
                    world_ranking_name: Some(&known),
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the player {string} of the team {string} was moved to the order {int}")]
fn the_team_player_was_moved_to_the_order(
    world: &mut Tournaments,
    name: String,
    team: String,
    order: i64,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamPlayerMoved(TeamPlayerMoved {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_id: player.id().to_string(),
        order: Number::from(order),
    }));
}

#[given(expr = "the players of the team {string} were spaced out")]
fn the_players_of_the_team_were_spaced_out(world: &mut Tournaments, team: String) {
    let team = world.team_of(&team);
    let mut players: Vec<TeamPlayer> = team.players().into_iter().cloned().collect();
    players.sort_by_key(TeamPlayer::order);
    let player_ids = players
        .iter()
        .map(|player| player.id().to_string())
        .collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamPlayersSpacedOut(TeamPlayersSpacedOut {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_ids,
    }));
}

#[when(expr = "the team {string} is added")]
fn the_team_is_added(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team);
    world.ask(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

#[when(expr = "the team {string} is updated")]
fn the_team_is_updated(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team_update);
    world.ask(|tournament, by, at| {
        let team = team_named(tournament, &name);
        update_team_now(tournament, &team, &said, by, at)
    });
}

#[when(expr = "the team {string} is updated by its id")]
fn the_team_is_updated_by_its_id(world: &mut Tournaments, id: String) {
    let said = std::mem::take(&mut world.team_update);
    world.ask(|tournament, by, at| {
        let name = said.name.clone().unwrap_or_else(|| "Australia".to_owned());
        let short = said.short.clone().unwrap_or_else(|| short_name_for(&name));
        tournament
            .update_team(
                &team_id_of(&id),
                &TeamDetails {
                    name: &name,
                    short_name: &short,
                    flag: said.flag.as_deref(),
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the team {string} is archived")]
fn the_team_is_archived(world: &mut Tournaments, name: String) {
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .archive_team(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the team {string} is archived by its id")]
fn the_team_is_archived_by_its_id(world: &mut Tournaments, id: String) {
    world.ask(|tournament, by, at| {
        tournament
            .archive_team(&team_id_of(&id), by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the team {string} is restored")]
fn the_team_is_restored(world: &mut Tournaments, name: String) {
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .restore_team(&id, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the team {string} is restored by its id")]
fn the_team_is_restored_by_its_id(world: &mut Tournaments, id: String) {
    world.ask(|tournament, by, at| {
        tournament
            .restore_team(&team_id_of(&id), by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(regex = r#"^the team "([^"]*)" is moved (up|down)$"#)]
fn the_team_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .move_team(&id, direction, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(regex = r#"^the team "([^"]*)" is moved (up|down) by its id$"#)]
fn the_team_is_moved_by_its_id(world: &mut Tournaments, id: String, direction: String) {
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    world.ask(|tournament, by, at| {
        tournament
            .move_team(&team_id_of(&id), direction, by, at)
            .map_err(|refusal| code(&refusal))
    });
}

#[when(expr = "the player {string} is added to the team {string}")]
fn the_player_is_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let wrn = world.player.world_ranking_name.clone();
    let id = world.team_player.id.clone();
    world.ask(|tournament, by, at| {
        let team = team_named(tournament, &team);
        add_team_player_now(
            tournament,
            &team,
            &name,
            id.as_deref(),
            wrn.as_deref(),
            by,
            at,
        )
    });
}

#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (updated|archived|restored|moved up|moved down)$"#
)]
fn the_team_player_is_changed(world: &mut Tournaments, name: String, team: String, what: String) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let (team_id, found) = team_or_new(&tournament, &team);
    let player_id = team_player_or_new(found.as_ref(), &name);
    let has_games = world
        .team_players_with_games
        .contains(&format!("{team}/{name}"));
    let said = world.player_update.clone();
    let existing = team_player_wrn(found.as_ref(), &name);
    let (by, at) = (world.by(), world.at());
    let mut tournament = tournament;
    let outcome = team_player_change(
        &mut tournament,
        &team_id,
        &player_id,
        &name,
        &said,
        existing.as_deref(),
        &what,
        has_games,
        &by,
        at,
    );
    world.keep_outcome(tournament, outcome);
}

#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (updated|archived|restored|moved up|moved down) by their ids?$"#
)]
fn the_team_player_is_changed_by_their_id(
    world: &mut Tournaments,
    id: String,
    team: String,
    what: String,
) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let team_id = team_ref_of(&tournament, &team);
    let player_id = team_player_id_of(&id);
    let has_games = world
        .team_players_with_games
        .contains(&format!("{team}/{id}"));
    let said = world.player_update.clone();
    let existing = tournament
        .teams()
        .into_iter()
        .find(|team| team.id() == &team_id)
        .and_then(|team| team_player_wrn(Some(team), "Sam Someone"));
    let (by, at) = (world.by(), world.at());
    let mut tournament = tournament;
    let outcome = team_player_change(
        &mut tournament,
        &team_id,
        &player_id,
        "Sam Someone",
        &said,
        existing.as_deref(),
        &what,
        has_games,
        &by,
        at,
    );
    world.keep_outcome(tournament, outcome);
}

#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is updated as a player of the team "([^"]*)"$"#
)]
fn the_team_player_is_updated_as_a_player_of_the_team(
    world: &mut Tournaments,
    name: String,
    team: String,
    other: String,
) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let (_, found) = team_or_new(&tournament, &team);
    let player_id = team_player_or_new(found.as_ref(), &name);
    let (other_id, _) = team_or_new(&tournament, &other);
    let (by, at) = (world.by(), world.at());
    let mut tournament = tournament;
    let outcome = tournament
        .update_team_player(
            &other_id,
            &player_id,
            &TeamPlayerDetails {
                name: &name,
                world_ranking_name: None,
            },
            &by,
            at,
        )
        .map_err(|refusal| code(&refusal));
    world.keep_outcome(tournament, outcome);
}

#[when(expr = "the player {string} is added to the team {string} by its id")]
fn the_player_is_added_to_the_team_by_its_id(world: &mut Tournaments, name: String, team: String) {
    let wrn = world.player.world_ranking_name.clone();
    world.ask(|tournament, by, at| {
        let team_id = team_ref_of(tournament, &team);
        tournament
            .add_team_player(
                &team_id,
                &TeamPlayerId::mint(),
                &TeamPlayerDetails {
                    name: &name,
                    world_ranking_name: wrn.as_deref(),
                },
                by,
                at,
            )
            .map_err(|refusal| code(&refusal))
    });
}

#[given(expr = "the update has the team fly the flag {string}")]
fn the_update_has_the_team_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.team_update.flag = Some(flag);
}

#[when(
    regex = r#"^the world ranking name of the player "([^"]*)" of the team "([^"]*)" is changed to "([^"]*)"$"#
)]
fn the_world_ranking_name_of_the_team_player_is_changed(
    world: &mut Tournaments,
    name: String,
    team: String,
    changed: String,
) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let (team_id, found) = team_or_new(&tournament, &team);
    let player_id = team_player_or_new(found.as_ref(), &name);
    let (by, at) = (world.by(), world.at());
    let mut tournament = tournament;
    let outcome = tournament
        .change_team_player_world_ranking_name(&team_id, &player_id, &changed, &by, at)
        .map_err(|refusal| code(&refusal));
    world.keep_outcome(tournament, outcome);
}

// One change to a team player, asked of the tournament as whoever asks, and refused as it is.
#[allow(clippy::too_many_arguments)]
fn team_player_change(
    tournament: &mut Tournament,
    team_id: &TeamId,
    player_id: &TeamPlayerId,
    name: &str,
    said: &PlayerSaid,
    existing: Option<&str>,
    what: &str,
    has_games: bool,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let outcome = match what {
        // An update says the ranking name it is given, and otherwise the one the player has, as the
        // old site's update does.
        "updated" => tournament.update_team_player(
            team_id,
            player_id,
            &TeamPlayerDetails {
                name: said.name.as_deref().unwrap_or(name),
                world_ranking_name: said.world_ranking_name.as_deref().or(existing),
            },
            by,
            at,
        ),
        "archived" => tournament.archive_team_player(team_id, player_id, has_games, by, at),
        "restored" => tournament.restore_team_player(team_id, player_id, by, at),
        "moved up" => tournament.move_team_player(team_id, player_id, Direction::Up, by, at),
        _ => tournament.move_team_player(team_id, player_id, Direction::Down, by, at),
    };
    outcome.map_err(|refusal| code(&refusal))
}

impl Tournaments {
    // The tournament a change left, with what it recorded, as a request's is kept; a refusal is
    // kept as the refusal, and the tournament it was asked of is what it was.
    fn keep_outcome(&mut self, tournament: Tournament, outcome: Result<(), String>) {
        if let Err(code) = outcome {
            self.refusal = Some(code);
        }
        self.tournament = Some(tournament);
    }
}

// What its teams are -------------------------------------------------------------------------

#[then(expr = "the tournament has the team {string}")]
fn the_tournament_has_the_team(world: &mut Tournaments, name: String) {
    team_named(world.tournament(), &name);
}

#[then(expr = "the tournament has no team {string}")]
fn the_tournament_has_no_team(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .teams()
            .iter()
            .all(|team| team.name().to_string() != name)
    );
}

#[then(regex = r#"^the tournament's (first|second|third|fourth|fifth) team is "([^"]*)"$"#)]
fn the_tournaments_nth_team_is(world: &mut Tournaments, ordinal: String, name: String) {
    let teams = world.tournament().teams();
    assert_eq!(
        teams
            .get(position_of(&ordinal))
            .map(|team| team.name().to_string()),
        Some(name)
    );
}

#[then(regex = r#"^the tournament's team "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_team_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        team_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

#[then(expr = "the tournament's team {string} is known for short as {string}")]
fn the_tournaments_team_is_known_for_short_as(
    world: &mut Tournaments,
    name: String,
    short: String,
) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .short_name()
            .to_string(),
        short
    );
}

#[then(expr = "the tournament's team {string} flies the flag {string}")]
fn the_tournaments_team_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

#[then(expr = "the tournament's team {string} has the slug {string}")]
fn the_tournaments_team_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(team_named(world.tournament(), &name).slug().as_str(), slug);
}

#[then(expr = "the tournament's team {string} has the order {int}")]
fn the_tournaments_team_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(team_named(world.tournament(), &name).order(), order);
}

#[then(expr = "the tournament's team {string} has no players")]
fn the_tournaments_team_has_no_players(world: &mut Tournaments, name: String) {
    assert!(team_named(world.tournament(), &name).players().is_empty());
}

#[then(expr = "the tournament's team {string} has the player {string}")]
fn the_tournaments_team_has_the_player(world: &mut Tournaments, name: String, player: String) {
    team_player_named(&team_named(world.tournament(), &name), &player);
}

#[then(expr = "the team {string} has no player {string}")]
fn the_team_has_no_player(world: &mut Tournaments, name: String, player: String) {
    let team = team_named(world.tournament(), &name);
    assert!(
        team.players()
            .iter()
            .all(|found| found.name().to_string() != player)
    );
}

#[then(expr = "the tournament's team {string} is known by {string}")]
fn the_tournaments_team_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(team_named(world.tournament(), &name).id().value(), id);
}

#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the order (\d+)$"#)]
fn the_player_of_the_team_has_the_order(
    world: &mut Tournaments,
    name: String,
    team: String,
    order: i64,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_player_of_the_team_has_the_slug(
    world: &mut Tournaments,
    name: String,
    team: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}

#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is known by "([^"]*)"$"#)]
fn the_player_of_the_team_is_known_by(
    world: &mut Tournaments,
    name: String,
    team: String,
    id: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).id().value(), id);
}

#[then(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the world ranking name "([^"]*)"$"#
)]
fn the_player_of_the_team_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    team: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (not )?archived$"#)]
fn the_player_of_the_team_is_archived(
    world: &mut Tournaments,
    name: String,
    team: String,
    not: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

#[then(expr = "the team {string} has the player {string}")]
fn the_team_has_the_player(world: &mut Tournaments, name: String, player: String) {
    team_player_named(&team_named(world.tournament(), &name), &player);
}

#[then(
    regex = r#"^the (?:tournament's )?team "([^"]*)"'s (first|second|third) player is "([^"]*)"$"#
)]
fn the_teams_nth_player_is(world: &mut Tournaments, name: String, ordinal: String, player: String) {
    let team = team_named(world.tournament(), &name);
    let players = team.players();
    assert_eq!(
        players
            .get(position_of(&ordinal))
            .map(|found| found.name().to_string()),
        Some(player)
    );
}

#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the world ranking name "([^"]*)"$"#)]
fn the_teams_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    team: String,
    name: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" is (not )?archived$"#)]
fn the_teams_player_is_archived(world: &mut Tournaments, team: String, name: String, not: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the order (\d+)$"#)]
fn the_teams_player_has_the_order(world: &mut Tournaments, team: String, name: String, order: i64) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_teams_player_has_the_slug(
    world: &mut Tournaments,
    team: String,
    name: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}

// What it recorded, and what the teams are ---------------------------------------------------

macro_rules! first_recorded_team {
    ($($text:literal => $function:ident, $kind:ident;)+) => {$(
        #[then($text)]
        fn $function(world: &mut Tournaments) {
            first_recorded_is(world, |event| matches!(event, Event::$kind(_)));
        }
    )+};
}

first_recorded_team! {
    "the first thing it recorded is a team being added" => the_first_thing_it_recorded_is_a_team_added, TeamAdded;
    "the first thing it recorded is a team being updated" => the_first_thing_it_recorded_is_a_team_updated, TeamUpdated;
    "the first thing it recorded is a team being archived" => the_first_thing_it_recorded_is_a_team_archived, TeamArchived;
    "the first thing it recorded is a team being restored" => the_first_thing_it_recorded_is_a_team_restored, TeamRestored;
    "the first thing it recorded is a team being moved" => the_first_thing_it_recorded_is_a_team_moved, TeamMoved;
    "the first thing it recorded is the teams being spaced out" => the_first_thing_it_recorded_is_the_teams_spaced_out, TeamsSpacedOut;
    "the first thing it recorded is a player in a team being added" => the_first_thing_it_recorded_is_a_team_player_added, TeamPlayerAdded;
    "the first thing it recorded is a player being added to a team" => the_first_thing_it_recorded_is_a_player_added_to_a_team, TeamPlayerAdded;
    "the first thing it recorded is a player in a team being updated" => the_first_thing_it_recorded_is_a_team_player_updated, TeamPlayerUpdated;
    "the first thing it recorded is a player in a team being archived" => the_first_thing_it_recorded_is_a_team_player_archived, TeamPlayerArchived;
    "the first thing it recorded is a player in a team being restored" => the_first_thing_it_recorded_is_a_team_player_restored, TeamPlayerRestored;
    "the first thing it recorded is a player in a team being moved" => the_first_thing_it_recorded_is_a_team_player_moved, TeamPlayerMoved;
    "the first thing it recorded is a team's players being spaced out" => the_first_thing_it_recorded_is_the_team_players_spaced_out, TeamPlayersSpacedOut;
}

#[then("the second thing it recorded is a team being moved")]
fn the_second_thing_it_recorded_is_a_team_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamMoved(_))),
        "{recorded:?}"
    );
}

#[then("the second thing it recorded is a player in a team being moved")]
fn the_second_thing_it_recorded_is_a_team_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamPlayerMoved(_))),
        "{recorded:?}"
    );
}

// A number as it is written in what is kept: a whole one as a whole number, and any other as it is.
fn kept_number(written: &str) -> Number {
    let value: f64 = written
        .parse()
        .unwrap_or_else(|_| panic!("{written} is no number"));
    if value.fract() == 0.0 {
        #[allow(clippy::cast_possible_truncation)]
        Number::from(value as i64)
    } else {
        Number::from_f64(value).expect("a number")
    }
}

// What was kept of a team, written over after the fact.
#[given(
    regex = r#"^the last thing kept has the team (short name|name|id|flag|slug|order|moment) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamAdded(event), "id") => event.team_id = kept,
        (Event::TeamAdded(event), "name") => event.name = kept,
        (Event::TeamAdded(event), "short name") => event.short_name = kept,
        (Event::TeamAdded(event), "flag") => event.flag = Some(kept),
        (Event::TeamAdded(event), "slug") => event.slug = kept,
        (Event::TeamAdded(event), "order") => event.order = number(),
        (Event::TeamAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamUpdated(event), "id") => event.team_id = kept,
        (Event::TeamUpdated(event), "name") => event.name = kept,
        (Event::TeamUpdated(event), "short name") => event.short_name = kept,
        (Event::TeamUpdated(event), "flag") => event.flag = Some(kept),
        (Event::TeamUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamArchived(event), "order") => event.order = number(),
        (Event::TeamArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamRestored(event), "moment") => event.occurred_at = kept,
        (Event::TeamMoved(event), "order") => event.order = number(),
        (Event::TeamMoved(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team to say of {other:?}"),
    }
    world.kept = Some(stream);
}

#[given(
    regex = r#"^the last thing kept has the team player (id|name|slug|order|moment|world ranking name) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team_player(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamPlayerAdded(event), "id") => event.player_id = kept,
        (Event::TeamPlayerAdded(event), "name") => event.name = kept,
        (Event::TeamPlayerAdded(event), "slug") => event.slug = kept,
        (Event::TeamPlayerAdded(event), "order") => event.order = number(),
        (Event::TeamPlayerAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerAdded(event), "world ranking name") => {
            event.world_ranking_name = Some(kept)
        }
        (Event::TeamPlayerUpdated(event), "name") => event.name = kept,
        (Event::TeamPlayerUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerUpdated(event), "world ranking name") => {
            event.world_ranking_name = Some(kept)
        }
        (Event::TeamPlayerArchived(event), "order") => event.order = number(),
        (Event::TeamPlayerArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerMoved(event), "order") => event.order = number(),
        (Event::TeamPlayerMoved(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerRestored(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team player to say of {other:?}"),
    }
    world.kept = Some(stream);
}

// What was kept of a team the tournament does not have, or of a player whose team it does not
// have, as nothing asked would have kept it.
#[given("the last thing kept is of a team the tournament does not have")]
fn the_last_thing_kept_is_of_a_team_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamUpdated(event) => event.team_id = nobody,
        Event::TeamArchived(event) => event.team_id = nobody,
        Event::TeamRestored(event) => event.team_id = nobody,
        Event::TeamMoved(event) => event.team_id = nobody,
        Event::TeamsSpacedOut(event) => event.team_ids[0] = nobody,
        other => panic!("not what is kept of a team: {other:?}"),
    }
    world.kept = Some(stream);
}

#[given("the last thing kept is of a team player the team does not have")]
fn the_last_thing_kept_is_of_a_team_player_the_team_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamPlayerUpdated(event) => event.team_id = nobody,
        Event::TeamPlayerArchived(event) => event.team_id = nobody,
        Event::TeamPlayerRestored(event) => event.team_id = nobody,
        Event::TeamPlayerMoved(event) => event.team_id = nobody,
        Event::TeamPlayersSpacedOut(event) => event.team_id = nobody,
        Event::TeamPlayerAdded(event) => event.team_id = nobody,
        other => panic!("not what is kept of a team player: {other:?}"),
    }
    world.kept = Some(stream);
}

// Tests ------------------------------------------------------------------------------------------

// What a scenario says a test is to be added as, or updated to, each as the feature writes it. A
// team is given as the feature gives it, by its name or by its id. What is left unsaid is the
// default a test added is given, or what the test already is when it is updated.
#[derive(Debug, Default, Clone)]
struct TestSaid {
    first: Option<String>,
    second: Option<String>,
    starts: Option<String>,
    finishes: Option<String>,
    expected_matches: Option<f64>,
    best_of: Option<f64>,
    // Nothing where the scenario says nothing of the group, and `Some(None)` where it says the
    // test is in no group.
    group: Option<Option<String>>,
}

// The day a test starts and finishes on where a scenario does not say, which is the first day
// of the tournament the scenarios are about.
const FIRST_DAY: &str = "2026-10-03";

fn day_moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&format!("{written}T00:00:00.000Z")).expect("a day")
}

fn day_written_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// Owned, so that the details built from it can borrow its teams and its group.
struct TestBase {
    first: TeamId,
    second: TeamId,
    starts: String,
    finishes: String,
    expected: f64,
    best_of: f64,
    group: Option<String>,
}

// What a test added is, where the scenario does not say: the defaults, with the teams it names.
// A team the tournament does not have is given a new id, so that it is refused as one it does not
// have, not failed to be asked at all.
fn base_of_new(tournament: &Tournament, said: &TestSaid) -> TestBase {
    TestBase {
        first: said
            .first
            .as_deref()
            .map_or_else(TeamId::mint, |written| team_ref_of(tournament, written)),
        second: said
            .second
            .as_deref()
            .map_or_else(TeamId::mint, |written| team_ref_of(tournament, written)),
        starts: said.starts.clone().unwrap_or_else(|| FIRST_DAY.to_owned()),
        finishes: said
            .finishes
            .clone()
            .unwrap_or_else(|| FIRST_DAY.to_owned()),
        expected: said.expected_matches.unwrap_or(1.0),
        best_of: said.best_of.unwrap_or(1.0),
        group: said.group.clone().flatten(),
    }
}

// What a test updated is, where the update says nothing of a part: what the test already is.
// A competition that is not a test is updated as a test added would be, so that the tournament
// refuses it for being no test.
fn test_as_updated(
    tournament: &Tournament,
    found: &CompetitionInTournament,
    said: &TestSaid,
) -> TestBase {
    let CompetitionShape::Test {
        first_team,
        second_team,
        starts,
        finishes,
        expected_matches,
        best_of,
        group,
    } = &found.shape
    else {
        return base_of_new(tournament, said);
    };
    TestBase {
        first: said.first.as_deref().map_or_else(
            || first_team.clone(),
            |written| team_ref_of(tournament, written),
        ),
        second: said.second.as_deref().map_or_else(
            || second_team.clone(),
            |written| team_ref_of(tournament, written),
        ),
        starts: said
            .starts
            .clone()
            .unwrap_or_else(|| day_written_of(*starts)),
        finishes: said
            .finishes
            .clone()
            .unwrap_or_else(|| day_written_of(*finishes)),
        expected: said
            .expected_matches
            .unwrap_or_else(|| expected_matches.count() as f64),
        best_of: said.best_of.unwrap_or_else(|| best_of.count() as f64),
        group: match &said.group {
            Some(group) => group.clone(),
            None => group.as_ref().map(|group| group.as_str().to_owned()),
        },
    }
}

// The details of a test as `base` says it is, which the tournament asks of, as it is asked
// when it is added or updated. A group too long, an expected number of matches or a best-of
// that is not a whole number from 1 up is refused here, as it would be on its own.
fn test_details_of<'a>(
    base: &'a TestBase,
    rules: Option<&'a CompetitionRulesSaid>,
) -> Result<TestDetails<'a>, String> {
    Ok(TestDetails {
        first_team: &base.first,
        second_team: &base.second,
        starts: day_moment(&base.starts),
        finishes: day_moment(&base.finishes),
        expected_matches: ExpectedMatches::from(base.expected).map_err(code_of)?,
        best_of: best_of_of(base.best_of)?,
        group: match &base.group {
            Some(name) => TestGroup::from(name).map_err(code_of)?,
            None => None,
        },
        rules,
    })
}

fn add_test_now(
    tournament: &mut Tournament,
    id: &CompetitionId,
    said: &TestSaid,
    rules: Option<&CompetitionRulesSaid>,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let base = base_of_new(tournament, said);
    let details = test_details_of(&base, rules)?;
    tournament
        .add_test(id, &details, by, at)
        .map_err(|refusal| code(&refusal))
}

#[allow(clippy::too_many_arguments)]
fn update_test_now(
    tournament: &mut Tournament,
    id: &CompetitionId,
    found: Option<&CompetitionInTournament>,
    said: &TestSaid,
    played: &TestPlayed,
    rules: Option<&CompetitionRulesSaid>,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let base = match found {
        Some(found) => test_as_updated(tournament, found, said),
        None => base_of_new(tournament, said),
    };
    let details = test_details_of(&base, rules)?;
    tournament
        .update_test(id, &details, played, by, at)
        .map_err(|refusal| code(&refusal))
}

// What has been played in the test named `name`, as the scenario says it: its matches started
// and the most games any two players have played, and whether it has a game in use at all.
fn played_of(world: &Tournaments, name: &str) -> TestPlayed {
    let mut played = world.tests_played.get(name).copied().unwrap_or_default();
    played.has_games |= world.competitions_with_games_kept.contains(name);
    played
}

fn team_name_for(tournament: &Tournament, id: &TeamId) -> String {
    tournament
        .teams()
        .into_iter()
        .find(|team| team.id() == id)
        .map(|team| team.name().to_string())
        .expect("the test is between a team the tournament has")
}

// The first and second team of the test `competition`, or a panic where it is not a test.
fn test_teams_of(competition: &CompetitionInTournament) -> (&TeamId, &TeamId) {
    match &competition.shape {
        CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } => (first_team, second_team),
        other => panic!("not a test: {other:?}"),
    }
}

fn test_details_kept(
    competition: &CompetitionInTournament,
) -> (ReadOnlyDate, ReadOnlyDate, u64, u64, Option<String>) {
    match &competition.shape {
        CompetitionShape::Test {
            starts,
            finishes,
            expected_matches,
            best_of,
            group,
            ..
        } => (
            *starts,
            *finishes,
            expected_matches.count(),
            best_of.count(),
            group.as_ref().map(|group| group.as_str().to_owned()),
        ),
        other => panic!("not a test: {other:?}"),
    }
}

// Taken, so that a test added next is not asked with what this one was given.
fn take_test_said(
    world: &mut Tournaments,
    first: String,
    second: String,
) -> (TestSaid, CompetitionId, Option<CompetitionRulesSaid>) {
    let mut said = std::mem::take(&mut world.test);
    said.first = Some(first);
    said.second = Some(second);
    let competition = std::mem::take(&mut world.competition);
    let id = competition
        .id
        .as_deref()
        .map_or_else(CompetitionId::mint, competition_id);
    (said, id, competition.rules)
}

// Recorded after what the stream already holds, as the scenario's steps happen in order.
fn the_test_was_added(world: &mut Tournaments, first: String, second: String) {
    let (said, id, rules) = take_test_said(world, first, second);
    world.happened(|tournament, by, at| {
        add_test_now(tournament, &id, &said, rules.as_ref(), by, at)
    });
}

// Shared by the given and the asked forms of a test's update, which differ only in how the
// update is recorded.
fn update_named_test(world: &mut Tournaments, name: &str, when_given: bool) {
    let found = world.competition_named(name);
    let id = found.reference.id().clone();
    let said = std::mem::take(&mut world.test_update);
    let played = played_of(world, name);
    let rules = world.competition_update.rules.clone();
    let update = |tournament: &mut Tournament, by: &Asker, at: ReadOnlyDate| {
        update_test_now(
            tournament,
            &id,
            Some(&found),
            &said,
            &played,
            rules.as_ref(),
            by,
            at,
        )
    };
    if when_given {
        world.happened(update);
    } else {
        world.ask(update);
    }
}

fn competition_by_id(world: &Tournaments, id: &CompetitionId) -> Option<CompetitionInTournament> {
    world
        .tournament()
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.id() == id)
        .cloned()
}

#[given(regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it$"#)]
fn the_test_between_was_added_to_it(world: &mut Tournaments, first: String, second: String) {
    the_test_was_added(world, first, second);
}

#[given(regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it as "([^"]*)"$"#)]
fn the_test_between_was_added_to_it_as(
    world: &mut Tournaments,
    first: String,
    second: String,
    id: String,
) {
    world.competition.id = Some(id);
    the_test_was_added(world, first, second);
}

#[given(
    regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it by an event that says nothing of Advantage$"#
)]
fn the_test_was_added_by_an_event_that_says_nothing_of_advantage(
    world: &mut Tournaments,
    first: String,
    second: String,
) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let (first, second) = (
        team_ref_of(&tournament, &first),
        team_ref_of(&tournament, &second),
    );
    let (by, at) = kept_competition_event(world);
    world.push_kept(Event::TestAdded(TestAdded {
        created_by: by,
        occurred_at: at,
        competition_id: CompetitionId::mint().to_string(),
        first_team_id: first.to_string(),
        second_team_id: second.to_string(),
        slug: "aus-v-eng".to_owned(),
        starts: FIRST_DAY.to_owned(),
        finishes: FIRST_DAY.to_owned(),
        group: None,
        order: Number::from(10_000),
        expected_matches: Number::from(1),
        best_of: Number::from(1),
        handicap: false,
        draws_allowed: false,
        world_rankings: false,
        maximum_hoops: Maybe::Value(Number::from(13)),
        advantage: None,
    }));
}

#[given(regex = r#"^the test "([^"]*)" was updated to be in the group "([^"]*)"$"#)]
fn the_test_was_updated_to_be_in_the_group(world: &mut Tournaments, name: String, group: String) {
    world.test_update.group = Some(Some(group));
    update_named_test(world, &name, true);
}

#[given(regex = r#"^the test "([^"]*)" was updated to be expected to have (\d+) match(?:es)?$"#)]
fn the_test_was_updated_to_be_expected_to_have(world: &mut Tournaments, name: String, count: f64) {
    world.test_update.expected_matches = Some(count);
    update_named_test(world, &name, true);
}

#[given(regex = r#"^the test "([^"]*)" was updated to have each match the best of (\d+)$"#)]
fn the_test_was_updated_to_have_each_match_the_best_of(
    world: &mut Tournaments,
    name: String,
    games: f64,
) {
    world.test_update.best_of = Some(games);
    update_named_test(world, &name, true);
}

#[given(regex = r#"^the test "([^"]*)" was updated to be between "([^"]*)" and "([^"]*)"$"#)]
fn the_test_was_updated_to_be_between(
    world: &mut Tournaments,
    name: String,
    first: String,
    second: String,
) {
    world.test_update.first = Some(first);
    world.test_update.second = Some(second);
    update_named_test(world, &name, true);
}

#[given(regex = r#"^the test is to start on "([^"]*)"$"#)]
fn the_test_is_to_start_on(world: &mut Tournaments, day: String) {
    world.test.starts = Some(day);
}

#[given(regex = r#"^the test is to finish on "([^"]*)"$"#)]
fn the_test_is_to_finish_on(world: &mut Tournaments, day: String) {
    world.test.finishes = Some(day);
}

#[given(regex = r#"^the test is to be expected to have (\d+) match(?:es)?$"#)]
fn the_test_is_to_be_expected_to_have(world: &mut Tournaments, count: f64) {
    world.test.expected_matches = Some(count);
}

#[given(regex = r#"^each match of the test is to be the best of (\d+)$"#)]
fn each_match_of_the_test_is_to_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.test.best_of = Some(games);
}

#[given(regex = r#"^the test is to be in the group "([^"]*)"$"#)]
fn the_test_is_to_be_in_the_group(world: &mut Tournaments, group: String) {
    world.test.group = Some(Some(group));
}

#[given("the test is to be in a group of 255 characters")]
fn the_test_is_to_be_in_a_group_of_255_characters(world: &mut Tournaments) {
    world.test.group = Some(Some("A".repeat(255)));
}

#[given(regex = r#"^the test "([^"]*)" has no games$"#)]
fn the_test_has_no_games(world: &mut Tournaments, name: String) {
    world.tests_played.insert(name, TestPlayed::default());
}

#[given(regex = r#"^the test "([^"]*)" has (\d+) match(?:es)? started$"#)]
fn the_test_has_matches_started(world: &mut Tournaments, name: String, started: u64) {
    let played = world.tests_played.entry(name).or_default();
    played.matches_started = started;
    played.has_games = started > 0;
}

#[given(regex = r#"^the most games two players have played in the test "([^"]*)" is (\d+)$"#)]
fn the_most_games_two_players_have_played_in_the_test(
    world: &mut Tournaments,
    name: String,
    games: u64,
) {
    world
        .tests_played
        .entry(name)
        .or_default()
        .most_games_between_two = games;
}

#[given(regex = r#"^the update has the test's (first|second) team be "([^"]*)"(?: by its id)?$"#)]
fn the_update_has_the_tests_team_be(world: &mut Tournaments, which: String, team: String) {
    if which == "first" {
        world.test_update.first = Some(team);
    } else {
        world.test_update.second = Some(team);
    }
}

#[given(regex = r#"^the update has the test (start|finish) on "([^"]*)"$"#)]
fn the_update_has_the_test_start_or_finish_on(world: &mut Tournaments, which: String, day: String) {
    if which == "start" {
        world.test_update.starts = Some(day);
    } else {
        world.test_update.finishes = Some(day);
    }
}

#[given(regex = r#"^the update has the test expected to have (\d+) match(?:es)?$"#)]
fn the_update_has_the_test_expected_to_have(world: &mut Tournaments, count: f64) {
    world.test_update.expected_matches = Some(count);
}

#[given(regex = r#"^the update has each match of the test be the best of (\d+)$"#)]
fn the_update_has_each_match_of_the_test_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.test_update.best_of = Some(games);
}

#[given(regex = r#"^the update has the test in the group "([^"]*)"$"#)]
fn the_update_has_the_test_in_the_group(world: &mut Tournaments, group: String) {
    world.test_update.group = Some(Some(group));
}

#[given("the update has the test in no group")]
fn the_update_has_the_test_in_no_group(world: &mut Tournaments) {
    world.test_update.group = Some(None);
}

#[given(regex = r#"^it was updated to start on "([^"]*)"$"#)]
fn it_was_updated_to_start_on(world: &mut Tournaments, day: String) {
    updated_with(
        world,
        Said {
            starts: Some(day_moment(&day).to_millis()),
            ..Said::default()
        },
    );
}

#[given(regex = r#"^it was updated to finish on "([^"]*)"$"#)]
fn it_was_updated_to_finish_on(world: &mut Tournaments, day: String) {
    updated_with(
        world,
        Said {
            finishes: Some(day_moment(&day).to_millis()),
            ..Said::default()
        },
    );
}

#[when(
    regex = r#"^the test between "([^"]*)" and "([^"]*)" is added(?: by the (?:first|second) team's id)?$"#
)]
fn the_test_between_is_added(world: &mut Tournaments, first: String, second: String) {
    let (said, id, rules) = take_test_said(world, first, second);
    world.ask(|tournament, by, at| add_test_now(tournament, &id, &said, rules.as_ref(), by, at));
}

#[when("a test between two teams is added")]
fn a_test_between_two_teams_is_added(world: &mut Tournaments) {
    let (said, id, rules) = take_test_said(world, "Australia".to_owned(), "England".to_owned());
    world.ask(|tournament, by, at| add_test_now(tournament, &id, &said, rules.as_ref(), by, at));
}

#[when(regex = r#"^the test "([^"]*)" is updated$"#)]
fn the_test_is_updated(world: &mut Tournaments, name: String) {
    update_named_test(world, &name, false);
}

#[when(regex = r#"^the test "([^"]*)" is updated by its id$"#)]
fn the_test_is_updated_by_its_id(world: &mut Tournaments, written: String) {
    let id = competition_id(&written);
    let found = competition_by_id(world, &id);
    let said = std::mem::take(&mut world.test_update);
    let name = found
        .as_ref()
        .map(|found| found.reference.name().to_string())
        .unwrap_or_default();
    let played = played_of(world, &name);
    let rules = world.competition_update.rules.clone();
    world.ask(|tournament, by, at| {
        update_test_now(
            tournament,
            &id,
            found.as_ref(),
            &said,
            &played,
            rules.as_ref(),
            by,
            at,
        )
    });
}

#[then(regex = r#"^the first team of the test "([^"]*)" is "([^"]*)"$"#)]
fn the_first_team_of_the_test_is(world: &mut Tournaments, name: String, team: String) {
    let found = competition_named(world.tournament(), &name);
    let (first, _) = test_teams_of(&found);
    assert_eq!(team_name_for(world.tournament(), first), team);
}

#[then(regex = r#"^the second team of the test "([^"]*)" is "([^"]*)"$"#)]
fn the_second_team_of_the_test_is(world: &mut Tournaments, name: String, team: String) {
    let found = competition_named(world.tournament(), &name);
    let (_, second) = test_teams_of(&found);
    assert_eq!(team_name_for(world.tournament(), second), team);
}

#[then(regex = r#"^the test "([^"]*)" starts on "([^"]*)"$"#)]
fn the_test_starts_on(world: &mut Tournaments, name: String, day: String) {
    let (starts, _, _, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(day_written_of(starts), day);
}

#[then(regex = r#"^the test "([^"]*)" finishes on "([^"]*)"$"#)]
fn the_test_finishes_on(world: &mut Tournaments, name: String, day: String) {
    let (_, finishes, _, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(day_written_of(finishes), day);
}

#[then(regex = r#"^the test "([^"]*)" is expected to have (\d+) match(?:es)?$"#)]
fn the_test_is_expected_to_have(world: &mut Tournaments, name: String, count: u64) {
    let (_, _, expected, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(expected, count);
}

#[then(regex = r#"^each match of the test "([^"]*)" is the best of (\d+)$"#)]
fn each_match_of_the_test_is_the_best_of(world: &mut Tournaments, name: String, games: u64) {
    let (_, _, _, best_of, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(best_of, games);
}

#[then(regex = r#"^the test "([^"]*)" is in the group "([^"]*)"$"#)]
fn the_test_is_in_the_group(world: &mut Tournaments, name: String, group: String) {
    let (_, _, _, _, kept) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(kept, Some(group));
}

#[then(regex = r#"^the test "([^"]*)" is in no group$"#)]
fn the_test_is_in_no_group(world: &mut Tournaments, name: String) {
    let (_, _, _, _, kept) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(kept, None);
}

#[then(regex = r#"^the second test "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_second_test_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    let second = world
        .tournament()
        .competitions()
        .into_iter()
        .filter(|competition| competition.reference.name().as_str() == name)
        .nth(1)
        .unwrap_or_else(|| panic!("the tournament has no second competition {name}"))
        .reference
        .slug()
        .to_string();
    assert_eq!(second, slug);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A feature with steps of
    // its own beside it, as the aggregate's id and value objects have, is run by that target, and
    // every other feature in this folder and beneath it is the aggregate's. These steps are not
    // another target's, so a feature named after them is run here and not left to nobody.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/tournament"
    );
    futures::executor::block_on(
        Tournaments::cucumber()
            .fail_on_skipped()
            .filter_run_and_exit(features, |feature, _, _| {
                feature.path.as_ref().is_some_and(|path| {
                    let stem = path
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                        .unwrap_or_default();
                    let steps = path.with_file_name(format!("{stem}.steps.rs"));
                    !steps.exists()
                        || steps.file_name() == std::path::Path::new(file!()).file_name()
                })
            }),
    );
}
