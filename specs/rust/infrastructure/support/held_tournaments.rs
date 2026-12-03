// The world of the tournaments the read models hold, and its steps: a tournament's events made as a
// feature says it is to be, projected into the read model on a database of the scenario's own, each
// append in a request of its own, as the projecting store makes one; and what the tables hold read
// back. Included by the steps of the features about the tournaments read models.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite as _, filter_for,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::tournament_contents::TournamentContents;
use croquetscores_infrastructure::tournaments::Tournaments;
use croquetscores_infrastructure::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};

use crate::database::ScenarioDatabase;

// What the tournaments are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    pub unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<Tournaments>,
    by_website: Arc<TournamentsByWebsite>,
    pub contents: Arc<TournamentContents>,
    pub search: Arc<SearchByWebsite>,
}

// Whoever manages, where nothing turns on it.
const MANAGER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

// Every change is made at the same moment, unless a scenario says when: when is not what most of
// these scenarios are about.
const AT: &str = "2026-09-26T10:00:00.000Z";

// What a tournament is to be, as an update says everything it is.
#[derive(Debug, Clone)]
pub struct ToBe {
    name: String,
    starts: String,
    finishes: String,
    sport: String,
    country: String,
    region: Option<String>,
    website: String,
    national: bool,
    international: bool,
}

impl ToBe {
    // The address a tournament is found at: the year it starts in, its sport and its name as a slug.
    fn address(&self) -> String {
        format!(
            "{}/{}/{}",
            &self.starts[..4],
            self.sport,
            self.name.to_lowercase().replace(' ', "-")
        )
    }

    // What an event of either kind says of it.
    fn says(&self, at: &str) -> Value {
        let mut said = json!({
            "createdBy": MANAGER,
            "occurredAt": at,
            "name": self.name,
            "starts": self.starts,
            "finishes": self.finishes,
            "format": "Standard",
            "sport": self.sport,
            "country": self.country,
            "national": self.national,
            "international": self.international,
            "address": self.address(),
        });
        if let Some(region) = &self.region {
            said["region"] = json!(region);
        }
        said
    }
}

// A row of the tournaments table, with its moments in milliseconds.
#[derive(Debug, Clone)]
pub struct HeldRow {
    name: String,
    website: String,
    starts: String,
    finishes: String,
    address: String,
    country: String,
    region: Option<String>,
    sport: String,
    archived: bool,
    archived_at: Option<i64>,
    national: bool,
    international: bool,
    changed_at: i64,
}

#[derive(Default, World)]
pub struct HeldTournaments {
    pub standing: Option<Standing>,
    // What each tournament the scenario has named is to be, by the name it is to have first.
    to_be: Vec<(String, ToBe)>,
    // Each tournament made, by the name the scenario goes on calling it, with its events.
    pub made: Vec<(String, TournamentId, Vec<Event>)>,
    // What the last reading back found in the tables.
    held: Vec<HeldRow>,
    // What the last asking of a list of tournaments answered.
    listed: Vec<TournamentOfWebsite>,
    // What the last asking of a website's years answered.
    years: Vec<i32>,
    // What the scenario chose to narrow a website's tournaments by.
    filter_chosen: FilterChosen,
    // Whether it is a list of tournaments, every website's or one website's, that was last looked
    // for, and not the tables' rows that were last read back.
    looked_for_a_list: bool,
    // Whether what is in each tournament is kept too, which only the features about it stand up.
    pub keeping_contents: bool,
    // Whether the names a search finds are kept too, which only the features about them stand up.
    pub keeping_search: bool,
    // What each player the scenario names is to be when they are added, as an event says it. Read
    // only by the steps of what is in a tournament, in support/kept_contents.rs, as are the two
    // below.
    #[allow(dead_code)]
    pub player_to_be: Vec<(String, Value)>,
    // Each player added, by the name the scenario goes on calling them, with the tournament they
    // were added to and what they are now, as an event says it.
    #[allow(dead_code)]
    pub players_made: Vec<(String, String, Value)>,
    // What the last reading back of a tournament's players found in the table, a row to each.
    #[allow(dead_code)]
    pub players_held: Vec<Value>,
    // A stream that is not a tournament's, where a scenario wrote to one.
    #[allow(dead_code)]
    pub other_stream: Option<String>,
}

impl std::fmt::Debug for HeldTournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tournaments")
            .field("held", &self.held)
            .field("listed", &self.listed)
            .field("years", &self.years)
            .finish_non_exhaustive()
    }
}

impl HeldTournaments {
    pub async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            self.standing = Some(Standing {
                read_model: Arc::new(Tournaments::new(Arc::clone(&unit_of_work))),
                by_website: Arc::new(TournamentsByWebsite::new(Arc::clone(&unit_of_work))),
                contents: Arc::new(TournamentContents::new(Arc::clone(&unit_of_work))),
                search: Arc::new(SearchByWebsite::new(Arc::clone(&unit_of_work))),
                unit_of_work,
                database,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    pub fn the_to_be_of(&mut self, name: &str) -> &mut ToBe {
        &mut self
            .to_be
            .iter_mut()
            .find(|(called, _)| called == name)
            .unwrap_or_else(|| panic!("Nothing says what {name} is to be."))
            .1
    }

    // Into the tournaments first and then what is in them, as the projecting store has them,
    // since what is in a tournament is kept with its sport and country as the tournaments hold
    // them.
    pub async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let keeping_contents = self.keeping_contents;
        let keeping_search = self.keeping_search;
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let contents = Arc::clone(&standing.contents);
        let search = Arc::clone(&standing.search);
        standing
            .unit_of_work
            .in_transaction(|| async {
                read_model.project(&stream, first, &events).await?;
                if keeping_contents {
                    contents.project(&stream, first, &events).await?;
                }
                if keeping_search {
                    search.project(&stream, first, &events).await?;
                }
                Ok(())
            })
            .await
            .expect("projected");
    }

    // Appends an event of `name`, saying `data`, to the tournament the scenario calls `called`.
    pub async fn append_to(&mut self, called: &str, name: &str, data: &Value) {
        let event = Event::from_stored(name, data).expect("an event");
        let at = self
            .made
            .iter()
            .position(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        let (_, id, events) = &mut self.made[at];
        events.push(event.clone());
        let (stream, first) = (
            id.value().to_owned(),
            u64::try_from(events.len()).expect("a count"),
        );
        self.project(stream, first, vec![event]).await;
    }

    // The tournament `called` updated to be as `change` leaves what it is to be, at `at`.
    pub async fn updated(&mut self, called: &str, at: &str, change: impl FnOnce(&mut ToBe)) {
        let mut now = self.the_to_be_of(called).clone();
        change(&mut now);
        // What it is now is what it is to be from here on, under the name it has.
        *self.the_to_be_of(called) = now.clone();
        self.append_to(called, "tournament-updated", &now.says(at))
            .await;
    }

    fn held(&self, name: &str) -> &HeldRow {
        self.held
            .iter()
            .find(|held| held.name == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.held))
    }
}

#[given(expr = "the tournaments read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.standing().await;
}

// What a tournament is to be -------------------------------------------------------------------

// A tournament of one day on Croquet Scores unless the scenario says otherwise, played in the
// region "vic" of the country "au".
#[given(expr = "a tournament {string} to start on {string}")]
fn a_tournament_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    let starts = format!("{day}T00:00:00.000Z");
    world.to_be.push((
        name.clone(),
        ToBe {
            name,
            finishes: starts.clone(),
            starts,
            sport: "ac".to_owned(),
            country: "au".to_owned(),
            region: Some("vic".to_owned()),
            website: "croquetscores.com".to_owned(),
            national: false,
            international: false,
        },
    ));
}

#[given(expr = "{string} to finish on {string}")]
fn to_finish_on(world: &mut HeldTournaments, name: String, day: String) {
    world.the_to_be_of(&name).finishes = format!("{day}T00:00:00.000Z");
}

// In the first sport the website offers, since a tournament on Gateball Scores is a game of
// gateball whatever else it is.
#[given(expr = "{string} to be on the website {string}")]
fn to_be_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    let to_be = world.the_to_be_of(&name);
    to_be.sport = if website == "gateballscores.com" {
        "gb"
    } else {
        "ac"
    }
    .to_owned();
    to_be.website = website;
}

#[given(expr = "{string} to be for the sport {string}")]
fn to_be_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    world.the_to_be_of(&name).sport = sport;
}

#[given(expr = "{string} to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    world.the_to_be_of(&name).country = country;
}

#[given(expr = "{string} to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    world.the_to_be_of(&name).region = Some(region);
}

#[given(expr = "{string} to be played in no region")]
fn to_be_played_in_no_region(world: &mut HeldTournaments, name: String) {
    world.the_to_be_of(&name).region = None;
}

#[given(expr = "{string} to be national")]
fn to_be_national(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (true, false);
}

#[given(expr = "{string} to be international")]
fn to_be_international(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (false, true);
}

// What is done to it ---------------------------------------------------------------------------

#[given(expr = "{string} is created by the account for {string}")]
async fn is_created(world: &mut HeldTournaments, name: String, _address: String) {
    let mut said = world.the_to_be_of(&name).says(AT);
    said["website"] = json!(world.the_to_be_of(&name).website);
    let event = Event::from_stored("tournament-created", &said).expect("an event");
    let id = TournamentId::mint();
    world.made.push((name, id.clone(), vec![event.clone()]));
    world.project(id.value().to_owned(), 1, vec![event]).await;
}

#[given(expr = "{string} is renamed {string}")]
async fn is_renamed(world: &mut HeldTournaments, name: String, renamed: String) {
    renamed_at(world, name, renamed, AT.replace(".000Z", "Z")).await;
}

#[given(expr = "{string} is renamed {string} at {string}")]
async fn is_renamed_at(world: &mut HeldTournaments, name: String, renamed: String, at: String) {
    renamed_at(world, name, renamed, at).await;
}

async fn renamed_at(world: &mut HeldTournaments, name: String, renamed: String, at: String) {
    // A moment is written to the millisecond, as events keep one.
    let at = at.replace('Z', ".000Z");
    world
        .updated(&name, &at, |to_be| to_be.name.clone_from(&renamed))
        .await;
    // Called by its new name from here on.
    let at = world
        .made
        .iter()
        .position(|(each, _, _)| *each == name)
        .expect("made");
    world.made[at].0.clone_from(&renamed);
    let to_be = world
        .to_be
        .iter_mut()
        .find(|(called, _)| *called == name)
        .expect("to be");
    to_be.0 = renamed;
}

// Its finish moved along with it where the new start is after it, since a tournament cannot finish
// before it starts, and what finish it has is not what these scenarios are about.
#[given(expr = "{string} is updated to start on {string}")]
async fn is_updated_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    let starts = format!("{day}T00:00:00.000Z");
    world
        .updated(&name, AT, |to_be| {
            if to_be.finishes < starts {
                to_be.finishes.clone_from(&starts);
            }
            to_be.starts = starts;
        })
        .await;
}

#[given(expr = "{string} is updated to be played in the country {string}")]
async fn is_updated_to_be_played_in(world: &mut HeldTournaments, name: String, country: String) {
    world
        .updated(&name, AT, |to_be| to_be.country = country)
        .await;
}

#[given(expr = "{string} is updated to be for the sport {string}")]
async fn is_updated_to_be_for(world: &mut HeldTournaments, name: String, sport: String) {
    world.updated(&name, AT, |to_be| to_be.sport = sport).await;
}

#[given(expr = "{string} is updated to be national")]
async fn is_updated_to_be_national(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (true, false);
        })
        .await;
}

#[given(expr = "{string} is updated to be international")]
async fn is_updated_to_be_international(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (false, true);
        })
        .await;
}

// Everything it is to be but its website, which a tournament keeps as it was created, said again as
// an update says it: what the scenario said it is to be since it was made.
#[given(expr = "{string} is updated to be as it is to be")]
async fn is_updated_to_be_as_it_is_to_be(world: &mut HeldTournaments, name: String) {
    world.updated(&name, AT, |_| {}).await;
}

#[given(expr = "{string} is archived")]
async fn is_archived(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": MANAGER, "occurredAt": AT});
    world.append_to(&name, "tournament-archived", &data).await;
}

#[given(expr = "{string} is restored")]
async fn is_restored(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": MANAGER, "occurredAt": AT});
    world.append_to(&name, "tournament-restored", &data).await;
}

// Every event of the one tournament the scenario made, from its first, as rebuilding would give
// them.
#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut HeldTournaments) {
    let (_, id, events) = world
        .made
        .first()
        .cloned()
        .expect("No tournament was made.");
    world.project(id.value().to_owned(), 1, events).await;
}

// What is held ------------------------------------------------------------------------------------

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    bool,
    Option<i64>,
    bool,
    bool,
    i64,
);

// The days as text, since a day is what is kept, and the moments in milliseconds.
#[when(expr = "the tournaments are read back")]
async fn read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<Row> = sqlx::query_as(
        "select name, website, to_char(starts, 'YYYY-MM-DD'), to_char(finishes, 'YYYY-MM-DD'),
                address, country, region, sport, archived,
                round(extract(epoch from archived_at) * 1000)::bigint,
                national, international,
                round(extract(epoch from changed_at) * 1000)::bigint
           from tournaments
          order by name",
    )
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    world.looked_for_a_list = false;
    world.held = rows
        .into_iter()
        .map(
            |(
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                archived_at,
                national,
                international,
                changed_at,
            )| HeldRow {
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                archived_at,
                national,
                international,
                changed_at,
            },
        )
        .collect();
}

#[then(regex = r"^(\d+) tournaments? (?:is|are) found$")]
fn so_many_are_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.held.len(), count, "{:?}", world.held);
}

#[then(expr = "{string} is found")]
fn is_found(world: &mut HeldTournaments, name: String) {
    if world.looked_for_a_list {
        listed(world, &name);
    } else {
        world.held(&name);
    }
}

#[then(expr = "{string} is not found")]
fn is_not_found(world: &mut HeldTournaments, name: String) {
    let among = world.held.iter().map(|held| &held.name);
    let among_listed = world.listed.iter().map(|listed| &listed.name);
    assert!(
        among.chain(among_listed).all(|found| *found != name),
        "{name} is found: {:?} {:?}",
        world.held,
        world.listed
    );
}

#[then(expr = "{string} is held as starting on {string}")]
fn held_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).starts, day);
}

#[then(expr = "{string} is held as finishing on {string}")]
fn held_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).finishes, day);
}

#[then(expr = "{string} is held at the address {string}")]
fn held_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.held(&name).address, address);
}

#[then(expr = "{string} is held as played in the country {string}")]
fn held_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(world.held(&name).country, country);
}

#[then(expr = "{string} is held as played in the region {string}")]
fn held_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    assert_eq!(world.held(&name).region.as_deref(), Some(region.as_str()));
}

#[then(expr = "{string} is held as played in no region")]
fn held_in_no_region(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).region, None);
}

#[then(expr = "{string} is held as for the sport {string}")]
fn held_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(world.held(&name).sport, sport);
}

#[then(expr = "{string} is held as on the website {string}")]
fn held_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    assert_eq!(world.held(&name).website, website);
}

#[then(expr = "{string} is held as national")]
fn held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(world.held(&name).national);
}

#[then(expr = "{string} is not held as national")]
fn not_held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(!world.held(&name).national);
}

#[then(expr = "{string} is held as international")]
fn held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(world.held(&name).international);
}

#[then(expr = "{string} is not held as international")]
fn not_held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(!world.held(&name).international);
}

#[then(expr = "the tournament {string} is held as archived")]
fn held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.held(&name).archived);
}

#[then(expr = "the tournament {string} is held as not archived")]
fn held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.held(&name).archived);
}

#[then(expr = "the tournament {string} is held as archived at {string}")]
fn held_archived_at(world: &mut HeldTournaments, name: String, moment: String) {
    let at = ReadOnlyDate::from_iso_string(&moment.replace('Z', ".000Z")).expect("a moment");
    assert_eq!(world.held(&name).archived_at, Some(at.to_millis()));
}

#[then(expr = "the tournament {string} is held as archived at no moment")]
fn held_archived_at_no_moment(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).archived_at, None);
}

#[then(expr = "the tournament {string} is held as last changed at {string}")]
fn held_last_changed_at(world: &mut HeldTournaments, name: String, moment: String) {
    let at = ReadOnlyDate::from_iso_string(&moment.replace('Z', ".000Z")).expect("a moment");
    assert_eq!(world.held(&name).changed_at, at.to_millis());
}

#[then(expr = "the tournament {string} is held as last changed no later than now")]
async fn held_last_changed_by_now(world: &mut HeldTournaments, name: String) {
    let at = world.held(&name).changed_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at <= now, "{at}");
}

// What is asked across the websites ---------------------------------------------------------------

#[when(expr = "the tournaments of every website are looked for")]
async fn every_website_looked_for(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async { by_website.with_sports().await })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

fn listed<'a>(world: &'a HeldTournaments, name: &str) -> &'a TournamentOfWebsite {
    world
        .listed
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} is not found: {:?}", world.listed))
}

#[then(expr = "{string} is found for the sport {string}")]
fn found_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(listed(world, &name).sport, sport);
}

#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut HeldTournaments) {
    assert!(world.listed.is_empty(), "{:?}", world.listed);
}

#[then(regex = r#"^the (first|second) tournament found is "(.*)"$"#)]
fn the_place_found_is(world: &mut HeldTournaments, place: String, name: String) {
    let at = usize::from(place == "second");
    assert_eq!(
        world.listed.get(at).map(|found| found.name.as_str()),
        Some(name.as_str()),
        "{:?}",
        world.listed
    );
}

// A website's tournaments starting -----------------------------------------------------------------

#[given(expr = "a filter of the country {string}")]
fn a_filter_of_the_country(world: &mut HeldTournaments, country: String) {
    world.filter_chosen.country = Some(country);
}

#[given(expr = "a filter of the region {string}")]
fn a_filter_of_the_region(world: &mut HeldTournaments, region: String) {
    world.filter_chosen.region = Some(region);
}

#[given(expr = "a filter of the sport {string}")]
fn a_filter_of_the_sport(world: &mut HeldTournaments, sport: String) {
    world.filter_chosen.sport = Some(sport);
}

// Those of `website` starting from `first` to `last`, narrowed by the filter the scenario chose,
// made as the application makes it.
async fn starting_looked_for(world: &mut HeldTournaments, website: &str, first: &str, last: &str) {
    let website = Website::from(website).expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async {
            by_website
                .starting_between(website, first, last, &filter)
                .await
        })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

#[when(expr = "the tournaments starting from {string} to {string} are looked for")]
async fn starting_from_looked_for(world: &mut HeldTournaments, first: String, last: String) {
    starting_looked_for(world, "croquetscores.com", &first, &last).await;
}

#[when(expr = "the tournaments starting on {string} from {string} to {string} are looked for")]
async fn starting_on_looked_for(
    world: &mut HeldTournaments,
    website: String,
    first: String,
    last: String,
) {
    starting_looked_for(world, &website, &first, &last).await;
}

#[then(expr = "{string} is found as starting on {string}")]
fn found_as_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).starts, day);
}

#[then(expr = "{string} is found as finishing on {string}")]
fn found_as_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).finishes, day);
}

#[then(expr = "{string} is found as played in the country {string}")]
fn found_as_played_in(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(listed(world, &name).country, country);
}

#[then(expr = "{string} is found at the address {string}")]
fn found_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(listed(world, &name).address, address);
}

// A website's years ------------------------------------------------------------------------------

// The years of a website, of one sport where the scenario says, asked as the application asks.
async fn years_looked_for(world: &mut HeldTournaments, website: &str, sport: Option<&str>) {
    let website = Website::from(website).expect("a website");
    let sport = sport.map(|code| Sport::from(code).expect("a sport"));
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let years = standing
        .unit_of_work
        .in_transaction(|| async { by_website.years_of(website, sport).await })
        .await
        .expect("looked for");
    world.years = years;
}

#[when(expr = "the years of {string} are looked for")]
async fn years_of_looked_for(world: &mut HeldTournaments, website: String) {
    years_looked_for(world, &website, None).await;
}

#[when(expr = "the years of {string} for the sport {string} are looked for")]
async fn years_of_the_sport_looked_for(
    world: &mut HeldTournaments,
    website: String,
    sport: String,
) {
    years_looked_for(world, &website, Some(&sport)).await;
}

#[then(regex = r"^the (first|second) year is (\d+)$")]
fn the_place_year_is(world: &mut HeldTournaments, place: String, year: i32) {
    let at = usize::from(place == "second");
    assert_eq!(world.years.get(at), Some(&year), "{:?}", world.years);
}

#[then(regex = r"^(\d+) years? (?:is|are) found$")]
fn so_many_years_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.years.len(), count, "{:?}", world.years);
}

#[then(expr = "no year is found")]
fn no_year_is_found(world: &mut HeldTournaments) {
    assert!(world.years.is_empty(), "{:?}", world.years);
}
