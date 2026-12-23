//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: the tests between two teams.

use super::super::super::world::{MadeTest, WebWorld};
use cucumber::given;
use serde_json::{Value, json};

use super::teams::team_of;
use super::{made, made_id, object, tournament_of, within};

#[given(expr = "the test is to be in the group {string}")]
async fn the_test_is_to_be_in_the_group(world: &mut WebWorld, group: String) {
    world
        .of_the_next_test
        .insert("group".to_owned(), json!(group));
}

/// What a value is as JavaScript's `String` writes it, where it is not already a string.
fn as_javascript_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

// A test between two teams, called by their short names, as "AUS v ENG": a match each, the best
// of 1, on the day the tournament starts.
#[given(expr = "{string} has added the test between {string} and {string} to {string}")]
async fn has_added_the_test_between_and_to(
    world: &mut WebWorld,
    manager: String,
    first: String,
    second: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament).clone();
    let day: String = as_javascript_string(found.request.get("starts"))
        .chars()
        .take(10)
        .collect();
    let one = team_of(world, &tournament, &first);
    let other = team_of(world, &tournament, &second);
    let mut request = object(json!({
        "firstTeam": one.id,
        "secondTeam": other.id,
        "starts": day,
        "finishes": day,
        "expectedMatches": 1,
        "bestOf": 1,
    }));
    for (name, value) in &world.of_the_next_test {
        request.insert(name.clone(), value.clone());
    }
    if let Some(rules) = world.of_the_next_block.get("rules") {
        request.insert("rules".to_owned(), rules.clone());
    }
    let body = json!({
        "manager": manager,
        "tournament": found.id,
        "test": request,
    });
    let id = made_id("add the test", "/tournaments/tests", body).await;
    world.tests.insert(
        within(
            &tournament,
            &format!("{} v {}", one.short_name, other.short_name),
        ),
        MadeTest { id, request },
    );
}

// The test changed by `change` to its request, told to the site, and kept as it now is.
async fn test_changed(
    world: &mut WebWorld,
    manager: &str,
    test: &str,
    tournament: &str,
    change: (&str, Value),
) {
    let found = world
        .tests
        .get(&within(tournament, test))
        .cloned()
        .unwrap_or_else(|| panic!("There is no test {test}."));
    let mut request = found.request.clone();
    request.insert(change.0.to_owned(), change.1);
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, tournament).id,
        "id": found.id,
        "test": request,
    });
    made("change the test", "/tournaments/tests/update", body).await;
    if let Some(kept) = world.tests.get_mut(&within(tournament, test)) {
        kept.request = request;
    }
}

#[given(expr = "{string} has given the test {string} of {string} {int} expected matches")]
async fn has_given_the_test_of_expected_matches(
    world: &mut WebWorld,
    manager: String,
    test: String,
    tournament: String,
    expected_matches: i64,
) {
    test_changed(
        world,
        &manager,
        &test,
        &tournament,
        ("expectedMatches", json!(expected_matches)),
    )
    .await;
}

#[given(expr = "{string} has given the test {string} of {string} matches each the best of {int}")]
async fn has_given_the_test_of_matches_each_the_best_of(
    world: &mut WebWorld,
    manager: String,
    test: String,
    tournament: String,
    best_of: i64,
) {
    test_changed(
        world,
        &manager,
        &test,
        &tournament,
        ("bestOf", json!(best_of)),
    )
    .await;
}

#[given(expr = "the test is to start on {string}")]
async fn the_test_is_to_start_on(world: &mut WebWorld, starts: String) {
    world
        .of_the_next_test
        .insert("starts".to_owned(), json!(starts));
}

#[given(expr = "the test is to finish on {string}")]
async fn the_test_is_to_finish_on(world: &mut WebWorld, finishes: String) {
    world
        .of_the_next_test
        .insert("finishes".to_owned(), json!(finishes));
}

#[given(expr = "the test is to be expected to have {int} matches")]
async fn the_test_is_to_be_expected_to_have_matches(world: &mut WebWorld, expected_matches: i64) {
    world
        .of_the_next_test
        .insert("expectedMatches".to_owned(), json!(expected_matches));
}

#[given(expr = "each match of the test is to be the best of {int}")]
async fn each_match_of_the_test_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world
        .of_the_next_test
        .insert("bestOf".to_owned(), json!(best_of));
}
