// The steps of the tournament's features, carried out against
// rust/crates/domain/src/tournaments/tournament.rs. Not a harness of cargo's: cucumber reads
// the features and calls these, and there are no tests besides (AI.md section 1).
use std::collections::HashSet;

use croquetscores_domain::accounts::account_id::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::common::read_only_date::ReadOnlyDate;
use croquetscores_domain::common::slug::Slug;
use croquetscores_domain::common::validation::Code;
use croquetscores_domain::common::website::Website;
use croquetscores_domain::events::{Event, TournamentArchived};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentDetails};
use croquetscores_domain::tournaments::tournament_id::TournamentId;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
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

#[derive(Debug, Default, World)]
struct Tournaments {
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

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Tournaments::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/tournament"
            )),
    );
}
