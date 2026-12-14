//! What the features of the public pages' markup share: a site with tournaments kept in it, a page
//! asked for at a website in a language, and what was answered. Asked with a plain request rather
//! than the browser, since what is read is the markup the site sends, and a browser would show the
//! page instead. The TypeScript harness's was `specs/web/support/publicPages.ts`.
//!
//! Here rather than beside one feature, because the canonical link, the page descriptions and the
//! manifest all say the same of the tournaments and of asking.
use std::collections::HashMap;
use std::sync::LazyLock;

use cucumber::{given, then, when};
use regex::Regex;
use reqwest::header::HeaderMap;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::control::{Method, call};
use super::http::client;
use super::site::site_told;
use super::world::{MadeTournament, WebWorld};

const ORGANISER: &str = "organiser@example.com";

/// What a page was answered with, and how it was asked for.
#[derive(Clone, Debug)]
pub struct PageAsked {
    /// Its HTTP status.
    pub status: u16,
    /// Its headers.
    pub headers: HeaderMap,
    /// Its body, as text.
    pub body: String,
}

/// The page last asked for.
///
/// # Panics
///
/// Where no page was asked for.
pub fn page_asked(world: &WebWorld) -> &PageAsked {
    world.kept::<PageAsked>().expect("No page was asked for.")
}

fn attribute(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Asks for `path` at `address`, in `language` where one is given.
///
/// # Panics
///
/// Where the site does not answer.
pub async fn ask_for(
    world: &mut WebWorld,
    path: &str,
    address: &str,
    language: Option<&str>,
) -> PageAsked {
    // Gathered by name first, so that what the step says is said in place of what the reader's
    // browser would have said, as the TypeScript harness's spread does.
    let mut headers: HashMap<String, String> = world
        .extra_headers
        .iter()
        .map(|(name, value)| (name.to_lowercase(), value.clone()))
        .collect();
    headers.insert("x-forwarded-host".to_owned(), address.to_owned());
    if let Some(language) = language {
        headers.insert("accept-language".to_owned(), language.to_owned());
    }
    let mut request = client().get(format!("{}{path}", world.base_url));
    for (name, value) in &headers {
        request = request.header(name, value);
    }
    let response = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let page = PageAsked {
        status: response.status().as_u16(),
        headers: response.headers().clone(),
        body: response.text().await.unwrap_or_default(),
    };
    world.keep(page.clone());
    page
}

/// What a `<meta>` is found by: its name, or its Open Graph property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaBy {
    /// Its `name`.
    Name,
    /// Its `property`.
    Property,
}

/// The content of the `<meta>` named `name`, or of the Open Graph `property`.
///
/// # Panics
///
/// Where no page was asked for.
pub fn meta_content(world: &WebWorld, by: MetaBy, name: &str) -> Option<String> {
    let by = match by {
        MetaBy::Name => "name",
        MetaBy::Property => "property",
    };
    // The name as written, since the TypeScript harness puts it into its pattern unescaped and a
    // name with a dot in it, as og:image is not, would otherwise be read differently here.
    let pattern =
        Regex::new(&format!(r#"<meta {by}="{name}" content="([^"]*)""#)).expect("the pattern");
    pattern
        .captures(&page_asked(world).body)
        .and_then(|found| found.get(1))
        .map(|found| attribute(found.as_str()))
}

static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<title>([^<]*)</title>").expect("the pattern"));

/// The title of the page last asked for.
///
/// # Panics
///
/// Where no page was asked for, or it has no title.
pub fn title_of(world: &WebWorld) -> String {
    let found = TITLE
        .captures(&page_asked(world).body)
        .and_then(|found| found.get(1))
        .expect("The page has no title.");
    attribute(found.as_str())
}

// Making tournaments ------------------------------------------------------------------------------

// The sports a scenario names, by the code the site keeps them by.
fn sport_code(name: &str) -> Option<&'static str> {
    match name {
        "Association Croquet" => Some("ac"),
        "Golf Croquet" => Some("gc"),
        "Gateball" => Some("gb"),
        _ => None,
    }
}

// The countries a scenario names, by their codes.
fn country_code(name: &str) -> Option<&'static str> {
    match name {
        "New Zealand" => Some("nz"),
        "South Georgia and the South Sandwich Islands" => Some("gs"),
        _ => None,
    }
}

/// The name of the tournament the scenario made last here.
struct LastName(String);

/// Whether the organiser of the scenario's tournaments has been made.
struct OrganiserMade;

/// What the control says of a tournament it made.
#[derive(Deserialize)]
struct Made {
    id: String,
    address: String,
}

async fn make_tournament(
    world: &mut WebWorld,
    name: &str,
    sport_name: &str,
    year: i64,
    website: &str,
) {
    if world.kept::<OrganiserMade>().is_none() {
        world.keep(OrganiserMade);
        let answer = call(
            Method::Post,
            "/accounts",
            Some(json!({ "emailAddress": ORGANISER })),
        )
        .await;
        assert_eq!(answer.status, 201, "The organiser was not made.");
    }
    let sport = sport_code(sport_name)
        .unwrap_or_else(|| panic!("The specs do not know the sport {sport_name}."));
    let day = format!("{year}-06-06T00:00:00Z");
    let request = json!({
        "name": name,
        "starts": day,
        "finishes": day,
        "format": "Standard",
        "sport": sport,
        "country": "au",
        "region": "vic",
    });
    let answer = call(
        Method::Post,
        "/tournaments",
        Some(json!({
            "manager": ORGANISER,
            "website": website,
            "tournament": request,
        })),
    )
    .await;
    assert_eq!(
        answer.status, 201,
        "The site would not make it: {} {}",
        answer.status, answer.body
    );
    let Made { id, address } = answer.json();
    let Value::Object(request) = request else {
        unreachable!("a tournament's request is an object")
    };
    world.tournaments.insert(
        name.to_owned(),
        MadeTournament {
            id,
            manager: ORGANISER.to_owned(),
            request,
            address,
        },
    );
    world.keep(LastName(name.to_owned()));
}

fn last_tournament(world: &WebWorld) -> String {
    let LastName(name) = world.kept::<LastName>().expect("No tournament was made.");
    name.clone()
}

async fn change_last(world: &mut WebWorld, changed: Map<String, Value>) {
    let name = last_tournament(world);
    let tournament = world
        .tournaments
        .get(&name)
        .unwrap_or_else(|| panic!("No tournament called {name} was made."));
    let mut request = tournament.request.clone();
    for (field, value) in changed {
        // Nothing said of a field is the field left out, as JSON leaves out what is undefined.
        if value.is_null() {
            request.remove(&field);
        } else {
            request.insert(field, value);
        }
    }
    let answer = call(
        Method::Post,
        "/tournaments/update",
        Some(json!({
            "manager": ORGANISER,
            "id": tournament.id,
            "tournament": request,
        })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not change it: {} {}",
        answer.status, answer.body
    );
    if let Some(tournament) = world.tournaments.get_mut(&name) {
        tournament.request = request;
    }
}

fn changes(changed: Value) -> Map<String, Value> {
    let Value::Object(changed) = changed else {
        unreachable!("what is changed is an object")
    };
    changed
}

#[given(regex = r#"^a tournament "([^"]*)" of (.+) in (\d+) on (\S+)$"#)]
async fn a_tournament_of_in_on(
    world: &mut WebWorld,
    name: String,
    sport: String,
    year: String,
    website: String,
) {
    let year = year.parse().expect("a year is a number");
    make_tournament(world, &name, &sport, year, &website).await;
}

#[given(expr = "a tournament with a name of {int} characters in {int} on {word}")]
async fn a_tournament_with_a_name_of_characters_in_on(
    world: &mut WebWorld,
    characters: usize,
    year: i64,
    website: String,
) {
    // Words of different lengths, since a name of one long word has nowhere to be cut, and with
    // capitals and small letters, which a name has to have. No longer than an address can be: the
    // router reads no more than a hundred characters of one, and an address is its name's letters
    // with a hyphen between its words.
    let words = ["Tournament", "Open", "Championship", "Classic", "Cup"];
    let mut name = String::new();
    let mut at = 0;
    while name.chars().count() < characters {
        if at != 0 {
            name.push(' ');
        }
        name.push_str(words[at % words.len()]);
        at += 1;
    }
    let name: String = name.chars().take(characters).collect();
    make_tournament(
        world,
        name.trim_end(),
        "Association Croquet",
        year,
        &website,
    )
    .await;
}

#[given(expr = "the tournament is moved to {int}")]
async fn the_tournament_is_moved_to(world: &mut WebWorld, year: i64) {
    let at = format!("{year}-06-06T00:00:00Z");
    change_last(world, changes(json!({ "starts": at, "finishes": at }))).await;
}

#[given(expr = "the tournament is renamed {string}")]
async fn the_tournament_is_renamed(world: &mut WebWorld, name: String) {
    let was = last_tournament(world);
    change_last(world, changes(json!({ "name": name }))).await;
    // Under its new name as well as its old one, as the TypeScript harness keeps the one made
    // under both. Copied rather than shared, so a change made after this is seen under the new
    // name only.
    let tournament = world.tournaments[&was].clone();
    world.tournaments.insert(name.clone(), tournament);
    world.keep(LastName(name));
}

// Not the steps that say what a tournament was made in, which begin the same: its format, sport,
// country and region, or no region. The TypeScript harness tells them apart by looking ahead,
// which the patterns here cannot do; a country's name begins with a capital letter, and none of
// theirs goes on with one.
#[given(regex = r"^the tournament is played in ([A-Z].*)$")]
async fn the_tournament_is_played_in(world: &mut WebWorld, country: String) {
    let code = country_code(&country)
        .unwrap_or_else(|| panic!("The specs do not know the country {country}."));
    change_last(
        world,
        changes(json!({ "country": code, "region": Value::Null })),
    )
    .await;
}

// A day written as "12 March 2026", as the moment that day begins in UTC.
fn day(written: &str) -> String {
    let at = jiff::civil::Date::strptime("%d %B %Y", written)
        .unwrap_or_else(|_| panic!("{written} is not a day."));
    format!("{at}T00:00:00.000Z")
}

#[given(regex = r"^the tournament is played from (.+) to (.+)$")]
async fn the_tournament_is_played_from_to(world: &mut WebWorld, first: String, last: String) {
    change_last(
        world,
        changes(json!({ "starts": day(&first), "finishes": day(&last) })),
    )
    .await;
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the page {string} is asked for at {string}")]
async fn the_page_is_asked_for_at(world: &mut WebWorld, path: String, address: String) {
    ask_for(world, &path, &address, None).await;
}

#[when(expr = "the page {string} is asked for at {string} in the language {string}")]
async fn the_page_is_asked_for_at_in_the_language(
    world: &mut WebWorld,
    path: String,
    address: String,
    language: String,
) {
    ask_for(world, &path, &address, Some(&language)).await;
}

#[when(expr = "the page of the tournament is asked for at {string}")]
async fn the_page_of_the_tournament_is_asked_for_at(world: &mut WebWorld, address: String) {
    let name = last_tournament(world);
    let path = format!("/{}", world.tournaments[&name].address);
    ask_for(world, &path, &address, None).await;
}

#[then("there is no such page")]
async fn there_is_no_such_page(world: &mut WebWorld) {
    assert_eq!(page_asked(world).status, 404);
}

// A site told search engines are welcome, as a deployment is told by its settings: another site,
// over the same database.
#[given("the site is told search engines are welcome")]
async fn the_site_is_told_search_engines_are_welcome(world: &mut WebWorld) {
    world.base_url = site_told(&[("SEARCH_ENGINES_WELCOME", "true")])
        .await
        .base_url;
}

// Told nothing, as a deployment that never set it is.
#[given("the site is told nothing about search engines")]
async fn the_site_is_told_nothing_about_search_engines(world: &mut WebWorld) {
    world.base_url = site_told(&[("SEARCH_ENGINES_WELCOME", "")]).await.base_url;
}

#[given("the site is told search engines are not welcome")]
async fn the_site_is_told_search_engines_are_not_welcome(world: &mut WebWorld) {
    world.base_url = site_told(&[("SEARCH_ENGINES_WELCOME", "false")])
        .await
        .base_url;
}

#[when(expr = "the robots file is asked for at {string}")]
async fn the_robots_file_is_asked_for_at(world: &mut WebWorld, address: String) {
    ask_for(world, "/robots.txt", &address, None).await;
}

#[when(expr = "the first part of the sitemap is asked for at {string}")]
async fn the_first_part_of_the_sitemap_is_asked_for_at(world: &mut WebWorld, address: String) {
    ask_for(world, "/sitemap-1.xml", &address, None).await;
}

#[when(expr = "the part {string} of the sitemap is asked for at {string}")]
async fn the_part_of_the_sitemap_is_asked_for_at(
    world: &mut WebWorld,
    part: String,
    address: String,
) {
    ask_for(world, &format!("/sitemap-{part}.xml"), &address, None).await;
}

#[when(expr = "the sitemap is asked for at {string}")]
async fn the_sitemap_is_asked_for_at(world: &mut WebWorld, address: String) {
    ask_for(world, "/sitemap.xml", &address, None).await;
}
