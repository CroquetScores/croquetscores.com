//! The tournaments a scenario says are already there, made by the site's own control as an
//! account that is there, and changed the way the form changes one: everything it is, said again,
//! with what the scenario changed. Known by the name the scenario gave them, and nothing but an id
//! and a name is kept of them here, the rest being what the site says. The TypeScript harness's was
//! `specs/web/support/tournaments.ts`.
//!
//! What the TypeScript harness leaves undefined, as a region a tournament is in none of, is
//! `null` here, and is left out of what the site is told, as `JSON.stringify` leaves an
//! undefined out: a request that said `null` would say something the scenario did not.

// The steps that say who changed a tournament ignore who it was, since the control is told as its
// manager, and cucumber's attribute hands every captured argument on by its name in code of its
// own beside the step, out of reach of an allow on the step.
#![expect(
    clippy::used_underscore_binding,
    reason = "cucumber hands on by name an argument a step ignores"
)]
use cucumber::given;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::control::{Answer, Method, call};
use super::headers::telling;
use super::world::{MadeTournament, WebWorld};

// What a tournament is when the scenario says nothing else: well made, in the sport and format
// its website offers first, from 3 to 5 October 2026, in Victoria.
fn usual(name: &str) -> Map<String, Value> {
    let Value::Object(usual) = json!({
        "name": name,
        "starts": "2026-10-03T00:00:00Z",
        "finishes": "2026-10-05T00:00:00Z",
        "format": "Standard",
        "sport": "ac",
        "country": "au",
        "region": "vic",
    }) else {
        unreachable!("an object written as one")
    };
    usual
}

// Where a country's tournaments are when one is moved to it, so that it is somewhere in it: the
// first of its regions, which a scenario that says which goes on to say so.
fn first_region_of(country: &str) -> Option<&'static str> {
    match country {
        "au" => Some("act"),
        "eg" => Some("cai"),
        "nz" => Some("auc"),
        "jp" => Some("aic"),
        _ => None,
    }
}

fn refused(what: &str, answer: &Answer) -> ! {
    panic!(
        "The site would not {what}: {} {}",
        answer.status, answer.body
    );
}

// Each of `more` said over what is there, in order, as the TypeScript harness's spreads say it,
// with what is left undefined left out.
fn spread(onto: &mut Map<String, Value>, more: &Map<String, Value>) {
    for (key, value) in more {
        onto.insert(key.clone(), value.clone());
    }
}

fn without_undefined(mut request: Map<String, Value>) -> Map<String, Value> {
    request.retain(|_, value| !value.is_null());
    request
}

/// Makes a tournament called `name`, as `manager`, on `website` where one is named, with
/// `changes` said over what it would otherwise be, and keeps it by its name as the tournament the
/// scenario made last.
///
/// # Panics
///
/// Where the site will not make it.
pub async fn create_tournament(
    world: &mut WebWorld,
    manager: &str,
    name: &str,
    website: Option<&str>,
    changes: &Map<String, Value>,
) {
    #[derive(Deserialize)]
    struct Made {
        id: String,
        address: String,
    }

    // The sport its website offers first, which is not croquet on a website for another game.
    let mut request = usual(name);
    spread(&mut request, &world.of_the_next);
    spread(&mut request, changes);
    if website.is_some_and(|website| website.starts_with("gateballscores")) {
        request.insert("sport".to_owned(), json!("gb"));
    }
    let request = without_undefined(request);
    let mut body = Map::new();
    body.insert("manager".to_owned(), json!(manager));
    if let Some(website) = website {
        body.insert("website".to_owned(), json!(website));
    }
    body.insert("tournament".to_owned(), Value::Object(request.clone()));
    let answer = call(Method::Post, "/tournaments", Some(Value::Object(body))).await;
    if answer.status != 201 {
        refused("make the tournament", &answer);
    }
    let Made { id, address } = answer.json();
    world.tournaments.insert(
        name.to_owned(),
        MadeTournament {
            id,
            manager: manager.to_owned(),
            request,
            address,
        },
    );
    world.last_tournament = Some(name.to_owned());
}

/// The tournament the scenario made and called `name`.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`.
pub fn found_named<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

/// Changes the tournament the scenario calls `name`, by telling the site everything it is again
/// with `changed` said over it.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`, or the site will not change it.
pub async fn change_tournament(world: &mut WebWorld, name: &str, changed: &Map<String, Value>) {
    let tournament = found_named(world, name);
    let mut request = tournament.request.clone();
    spread(&mut request, changed);
    let request = without_undefined(request);
    let answer = call(
        Method::Post,
        "/tournaments/update",
        Some(json!({
            "manager": tournament.manager,
            "id": tournament.id,
            "tournament": request,
        })),
    )
    .await;
    if answer.status != 200 {
        refused("change the tournament", &answer);
    }
    world
        .tournaments
        .get_mut(name)
        .expect("the tournament found a moment ago")
        .request = request;
}

fn moment(date: &str) -> String {
    format!("{date}T00:00:00Z")
}

// What a step changes, written as the object it is.
fn changes(changed: Value) -> Map<String, Value> {
    let Value::Object(changed) = changed else {
        unreachable!("the changes written as an object")
    };
    changed
}

#[given(expr = "{string} has created the tournament {string}")]
async fn has_created_the_tournament(world: &mut WebWorld, manager: String, name: String) {
    create_tournament(world, &manager, &name, None, &Map::new()).await;
}

#[given(expr = "{string} has created the tournament {string} on the website {string}")]
async fn has_created_the_tournament_on_the_website(
    world: &mut WebWorld,
    manager: String,
    name: String,
    website: String,
) {
    create_tournament(world, &manager, &name, Some(&website), &Map::new()).await;
}

#[given(expr = "the tournament {string} starts on {string}")]
async fn the_tournament_starts_on(world: &mut WebWorld, name: String, date: String) {
    // A one-day tournament, until the scenario says it finishes later.
    change_tournament(
        world,
        &name,
        &changes(json!({ "starts": moment(&date), "finishes": moment(&date) })),
    )
    .await;
}

#[given(expr = "the tournament {string} finishes on {string}")]
async fn the_tournament_finishes_on(world: &mut WebWorld, name: String, date: String) {
    change_tournament(world, &name, &changes(json!({ "finishes": moment(&date) }))).await;
}

#[given(expr = "the tournament {string} is for the sport {string}")]
async fn the_tournament_is_for_the_sport(world: &mut WebWorld, name: String, sport: String) {
    change_tournament(world, &name, &changes(json!({ "sport": sport }))).await;
}

#[given(expr = "the tournament {string} is played in the country {string}")]
async fn the_tournament_is_played_in_the_country(
    world: &mut WebWorld,
    name: String,
    country: String,
) {
    let region = first_region_of(&country)
        .unwrap_or_else(|| panic!("The scenarios do not know the regions of {country}."));
    change_tournament(
        world,
        &name,
        &changes(json!({ "country": country, "region": region })),
    )
    .await;
}

#[given(expr = "the tournament {string} is played in the region {string}")]
async fn the_tournament_is_played_in_the_region(
    world: &mut WebWorld,
    name: String,
    region: String,
) {
    change_tournament(world, &name, &changes(json!({ "region": region }))).await;
}

#[given(expr = "the tournament {string} is national")]
async fn the_tournament_is_national(world: &mut WebWorld, name: String) {
    change_tournament(world, &name, &changes(json!({ "national": true }))).await;
}

#[given(expr = "the tournament {string} is international")]
async fn the_tournament_is_international(world: &mut WebWorld, name: String) {
    change_tournament(world, &name, &changes(json!({ "international": true }))).await;
}

#[given(expr = "{string} has archived the tournament {string}")]
async fn has_archived_the_tournament(world: &mut WebWorld, manager: String, name: String) {
    let answer = call(
        Method::Post,
        "/tournaments/archive",
        Some(json!({ "manager": manager, "id": found_named(world, &name).id })),
    )
    .await;
    if answer.status != 200 {
        refused("archive the tournament", &answer);
    }
}

// The website the site is asked for, as something in front of it would say (the site trusts the
// machine the specs run on to say so).
#[given(expr = "a site served as {string}")]
async fn a_site_served_as(world: &mut WebWorld, host: String) {
    telling(world, "x-forwarded-host", &host).await;
}

// A tournament in each of a run of years, each called "Open" and the year, for a scenario that
// wants many years to be there and cares about none of them.
#[given(expr = "{string} manages a tournament in each year from {int} to {int}")]
async fn manages_a_tournament_in_each_year(
    world: &mut WebWorld,
    manager: String,
    from: i32,
    to: i32,
) {
    for year in from..=to {
        let name = format!("Open {year}");
        create_tournament(world, &manager, &name, None, &Map::new()).await;
        let at = format!("{year}-06-06T00:00:00Z");
        change_tournament(
            world,
            &name,
            &changes(json!({ "starts": at, "finishes": at })),
        )
        .await;
    }
}

// Said of the next tournaments the scenario creates, until it says otherwise.
#[given(expr = "the tournament is to start at {string}")]
async fn the_tournament_is_to_start_at(world: &mut WebWorld, moment: String) {
    world.of_the_next.insert("starts".to_owned(), json!(moment));
    world
        .of_the_next
        .insert("finishes".to_owned(), json!(moment));
}

// Each called "Tournament 1", "Tournament 2" and so on, for a scenario that wants many and cares
// about none of them.
#[given(expr = "{string} has created {int} tournaments")]
async fn has_created_tournaments(world: &mut WebWorld, manager: String, count: u32) {
    for each in 1..=count {
        create_tournament(
            world,
            &manager,
            &format!("Tournament {each}"),
            None,
            &Map::new(),
        )
        .await;
    }
}

#[given(expr = "{string} has moved the tournament {string} to the sport {string}")]
async fn has_moved_the_tournament_to_the_sport(
    world: &mut WebWorld,
    _manager: String,
    name: String,
    sport: String,
) {
    change_tournament(world, &name, &changes(json!({ "sport": sport }))).await;
}

// A tournament that finishes when the scenario says, and not on the third day.
#[given(expr = "the tournament is to finish at {string}")]
async fn the_tournament_is_to_finish_at(world: &mut WebWorld, moment: String) {
    world
        .of_the_next
        .insert("finishes".to_owned(), json!(moment));
}

// As many tournaments as a scenario needs to have a page of results, called by a name and a
// number, each made as the organiser the scenarios keep.
#[given(regex = r#"^(\d+) tournaments are called "([^"]*)" followed by a number$"#)]
async fn tournaments_are_called_followed_by_a_number(
    world: &mut WebWorld,
    count: u32,
    name: String,
) {
    for number in 1..=count {
        create_tournament(
            world,
            "organiser@example.com",
            &format!("{name} {number}"),
            None,
            &Map::new(),
        )
        .await;
    }
}

#[given(expr = "{string} has renamed the tournament {string} to {string}")]
async fn has_renamed_the_tournament(
    world: &mut WebWorld,
    _manager: String,
    name: String,
    renamed: String,
) {
    change_tournament(world, &name, &changes(json!({ "name": renamed }))).await;
    // Known by both names, as the TypeScript harness knows it. There the two names hold one
    // object, so a change made by either is seen by both; here each holds a copy, which is the
    // same until a scenario changes it by one name and then by the other, which none does.
    let found = found_named(world, &name).clone();
    world.tournaments.insert(renamed, found);
}

#[given(expr = "{string} has moved the tournament {string} to the country {string}")]
async fn has_moved_the_tournament_to_the_country(
    world: &mut WebWorld,
    _manager: String,
    name: String,
    country: String,
) {
    // In no region of it until the scenario says which.
    change_tournament(
        world,
        &name,
        &changes(json!({ "country": country, "region": null })),
    )
    .await;
}

#[given(
    expr = "{string} has set the days of the tournament {string} to start on {string} and finish on {string}"
)]
async fn has_set_the_days_of_the_tournament(
    world: &mut WebWorld,
    _manager: String,
    name: String,
    starts: String,
    finishes: String,
) {
    change_tournament(
        world,
        &name,
        &changes(json!({ "starts": moment(&starts), "finishes": moment(&finishes) })),
    )
    .await;
}

// A name of the length the scenario wants, for a name too long to say twice.
#[given(expr = "{string} has created the tournament with a name of {int} letters")]
async fn has_created_the_tournament_with_a_name_of_letters(
    world: &mut WebWorld,
    manager: String,
    letters: usize,
) {
    let name: String = "Rankings"
        .chars()
        .chain(std::iter::repeat('x'))
        .take(letters)
        .collect();
    create_tournament(world, &manager, &name, None, &Map::new()).await;
}

#[given(expr = "the tournament is to be played in the country {string}")]
async fn the_tournament_is_to_be_played_in_the_country(world: &mut WebWorld, country: String) {
    // In no region of it, since the regions are the country's own.
    world
        .of_the_next
        .insert("country".to_owned(), json!(country));
    world.of_the_next.insert("region".to_owned(), Value::Null);
}
