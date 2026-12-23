//! The competitions, players and games a scenario says are already there, added by the site's own
//! control as the manager who made the tournament, and known by the names the scenario gave them.
//! What the site hands back is an id for each, which is all that is kept; the rest is what the
//! pages say.

// The steps, a module for each kind of thing already there.
mod blocks_and_swiss;
mod games;
mod knockouts;
mod notes_and_commentaries;
mod players;
mod rules;
mod team_tests;
mod teams;

use std::collections::HashMap;

use cucumber::given;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::super::running::control::{Method, call};
use super::super::world::{MadeTournament, WebWorld};

#[derive(Deserialize)]
struct Made {
    id: String,
}

/// What the site is told, and what it answers with the id of: the id where it made something,
/// and nothing where it only did what it was told.
///
/// # Panics
///
/// Where the site will not do it.
pub async fn made(what: &str, path: &str, body: Value) -> Option<String> {
    let answer = call(Method::Post, path, Some(body)).await;
    assert!(
        answer.status == 201 || answer.status == 200,
        "The site would not {what}: {} {}",
        answer.status,
        answer.body
    );
    (answer.status == 201).then(|| answer.json::<Made>().id)
}

// What was made, by the id the site gave it; a site that made nothing it can name is a failure
// here rather than a step later.
async fn made_id(what: &str, path: &str, body: Value) -> String {
    made(what, path, body)
        .await
        .unwrap_or_else(|| panic!("The site gave no id when told to {what}."))
}

/// The tournament the scenario made and called `name`.
///
/// # Panics
///
/// Where the scenario made none called that.
pub fn tournament_of<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

/// What `map` holds for `key`.
///
/// # Panics
///
/// Where it holds nothing, saying there is no `what`.
pub fn held(map: &HashMap<String, String>, key: &str, what: &str) -> String {
    map.get(key)
        .cloned()
        .unwrap_or_else(|| panic!("There is no {what}."))
}

/// A thing of a tournament is known by its name and the tournament's.
pub fn within(tournament: &str, name: &str) -> String {
    format!("{tournament}\u{0}{name}")
}

/// The id of the competition `competition` of `tournament`, a test among them.
///
/// # Panics
///
/// Where the scenario added none called that.
pub fn competition_id(world: &WebWorld, tournament: &str, competition: &str) -> String {
    if let Some(id) = world.competitions.get(&within(tournament, competition)) {
        return id.clone();
    }
    if let Some(test) = world.tests.get(&within(tournament, competition)) {
        return test.id.clone();
    }
    // Archiving gives a competition a number after its name, so that the name can be used again;
    // the one that was archived is the one it was called before.
    let unnumbered = regex::Regex::new(r" \(\d+\)$")
        .expect("the pattern")
        .replace(competition, "");
    if let Some(id) = world.competitions.get(&within(tournament, &unnumbered)) {
        return id.clone();
    }
    held(
        &world.competitions,
        &within(tournament, competition),
        &format!("competition called {competition} in {tournament}"),
    )
}

/// The id a game names `player` by: those entered in a block, and the team players of a test,
/// which has nobody entered.
///
/// # Panics
///
/// Where `player` is neither.
pub fn entered_id(world: &WebWorld, tournament: &str, competition: &str, player: &str) -> String {
    if world.tests.contains_key(&within(tournament, competition))
        && let Some(id) = world.team_players.get(&within(tournament, player))
    {
        return id.clone();
    }
    held(
        &world.entered,
        &within(&within(tournament, competition), player),
        &format!("{player} in {competition} of {tournament}"),
    )
}

/// `extra`'s fields after `body`'s, as a spread after them writes them.
fn spread(mut body: Map<String, Value>, extra: &Map<String, Value>) -> Value {
    for (name, value) in extra {
        body.insert(name.clone(), value.clone());
    }
    Value::Object(body)
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!("written as an object"),
    }
}

// The format the next tournament is played in, which is the standard one unless the scenario says
// otherwise.
#[given(expr = "the tournament is to be played in the format {string}")]
async fn the_tournament_is_to_be_played_in_the_format(world: &mut WebWorld, format: String) {
    world.of_the_next.insert("format".to_owned(), json!(format));
}

// A knockout of a number of places, each round the best of 1 unless the scenario says otherwise,
// for four places where it says nothing.
const ROUNDS_AT: [&str; 4] = ["first", "second", "third", "fourth"];

/// The id every bye is known by, which is no player's.
pub const BYE: &str = "tournament-player/00000000-0000-0000-0000-000000000000";

#[given(expr = "the tournament is to be for the sport {string}")]
async fn the_tournament_is_to_be_for_the_sport(world: &mut WebWorld, sport: String) {
    world.of_the_next.insert("sport".to_owned(), json!(sport));
}
