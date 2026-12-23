//! What a reader, or an app with their key, asks of the API for the tournaments they look after,
//! the years they have them in, and the names the website's tournaments are called by
//! (`my_tournaments.feature`).
use cucumber::{then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, told};
use crate::support::running::control::encoded;
use crate::support::world::WebWorld;

fn tournaments_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "tournaments")
}

fn tournament_called(world: &WebWorld, name: &str) -> Value {
    tournaments_of(world)
        .into_iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "my tournaments in {int} are asked for")]
async fn my_tournaments_in_year_are_asked_for(world: &mut WebWorld, year: i64) {
    let path = format!("/api/v1/my/tournaments?year={year}");
    told(world, Method::GET, &path, None).await;
}

// Said as text, for a year that is not a number.
#[when(expr = "my tournaments in {string} are asked for")]
async fn my_tournaments_in_text_are_asked_for(world: &mut WebWorld, year: String) {
    // As encodeURIComponent writes a space, which a form would write as a plus.
    let year = encoded(&year).replace('+', "%20");
    let path = format!("/api/v1/my/tournaments?year={year}");
    told(world, Method::GET, &path, None).await;
}

#[when("my tournaments are asked for with no year")]
async fn my_tournaments_are_asked_for_with_no_year(world: &mut WebWorld) {
    told(world, Method::GET, "/api/v1/my/tournaments", None).await;
}

// Where the website's own pages asked for them before the API did.
#[when(expr = "my tournaments in {int} are asked for at the address they were at")]
async fn my_tournaments_are_asked_for_where_they_were(world: &mut WebWorld, year: i64) {
    asked_as_caller(world, &format!("/api/site/my/tournaments?year={year}")).await;
}

#[then(expr = "my tournaments hold the tournament {string}")]
async fn my_tournaments_hold_the_tournament(world: &mut WebWorld, name: String) {
    tournament_called(world, &name);
}

#[then(expr = "my tournaments do not hold the tournament {string}")]
async fn my_tournaments_do_not_hold_the_tournament(world: &mut WebWorld, name: String) {
    assert!(
        !tournaments_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is listed."
    );
}

#[then("my tournaments are none")]
async fn my_tournaments_are_none(world: &mut WebWorld) {
    let tournaments = tournaments_of(world);
    assert!(tournaments.is_empty(), "{tournaments:?}");
}

#[then(expr = "my tournaments hold the tournament {string} before the tournament {string}")]
async fn my_tournaments_hold_the_tournament_before(
    world: &mut WebWorld,
    first: String,
    second: String,
) {
    let names: Vec<String> = tournaments_of(world)
        .iter()
        .map(|each| each["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let one = names.iter().position(|each| *each == first);
    let other = names.iter().position(|each| *each == second);
    let (Some(one), Some(other)) = (one, other) else {
        panic!("Both are not listed: {}", names.join(", "));
    };
    assert!(one < other, "\"{first}\" is not before \"{second}\".");
}

#[then(expr = "the reader's part in the tournament {string} is {string}")]
async fn the_readers_part_in_the_tournament_is(world: &mut WebWorld, name: String, part: String) {
    assert_eq!(tournament_called(world, &name)["part"], Value::String(part));
}

#[then(expr = "the address of the tournament {string} is {string}")]
async fn the_address_of_the_tournament_is(world: &mut WebWorld, name: String, address: String) {
    assert_eq!(
        tournament_called(world, &name)["address"],
        Value::String(address)
    );
}

#[then(expr = "my tournaments say the tournament {string} starts on {string}")]
async fn my_tournaments_say_the_tournament_starts_on(
    world: &mut WebWorld,
    name: String,
    day: String,
) {
    assert_eq!(
        tournament_called(world, &name)["starts"],
        Value::String(day)
    );
}

#[then(expr = "my tournaments say the tournament {string} finishes on {string}")]
async fn my_tournaments_say_the_tournament_finishes_on(
    world: &mut WebWorld,
    name: String,
    day: String,
) {
    assert_eq!(
        tournament_called(world, &name)["finishes"],
        Value::String(day)
    );
}

#[then(expr = "my tournaments say the tournament {string} is archived")]
async fn my_tournaments_say_the_tournament_is_archived(world: &mut WebWorld, name: String) {
    assert_eq!(
        tournament_called(world, &name)["archived"],
        Value::Bool(true)
    );
}

#[then("the API says the reader is no administrator")]
async fn the_api_says_the_reader_is_no_administrator(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(
        answer.field("administrator"),
        Some(&Value::Bool(false)),
        "{}",
        answer.body
    );
}

#[then("the API says the reader is an administrator")]
async fn the_api_says_the_reader_is_an_administrator(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(
        answer.field("administrator"),
        Some(&Value::Bool(true)),
        "{}",
        answer.body
    );
}

// ---- The years

#[when("my years are asked for")]
async fn my_years_are_asked_for(world: &mut WebWorld) {
    told(world, Method::GET, "/api/v1/my/tournament-years", None).await;
}

#[when("my years are asked for at the address they were at")]
async fn my_years_are_asked_for_where_they_were(world: &mut WebWorld) {
    asked_as_caller(world, "/api/site/my/tournament-years").await;
}

#[then(regex = r"^my years are (none|\d{4}(?: then \d{4})*)$")]
async fn my_years_are(world: &mut WebWorld, said: String) {
    let expected: Vec<Value> = if said == "none" {
        Vec::new()
    } else {
        said.split(" then ")
            .map(|year| json!(year.parse::<i64>().expect("a year written in figures")))
            .collect()
    };
    assert_eq!(list_of(world, "years"), expected);
}

// ---- The names

#[when("the tournament names are asked for")]
async fn the_tournament_names_are_asked_for(world: &mut WebWorld) {
    told(world, Method::GET, "/api/v1/tournaments/names", None).await;
}

#[when("the tournament names are asked for at the address they were at")]
async fn the_tournament_names_are_asked_for_where_they_were(world: &mut WebWorld) {
    asked_as_caller(world, "/api/site/tournaments/names").await;
}

#[then(expr = "the tournament names hold {string}")]
async fn the_tournament_names_hold(world: &mut WebWorld, name: String) {
    assert!(
        list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is not there."
    );
}

#[then(expr = "the tournament names do not hold {string}")]
async fn the_tournament_names_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is there."
    );
}

#[then("the tournament names are none")]
async fn the_tournament_names_are_none(world: &mut WebWorld) {
    let names = list_of(world, "names");
    assert!(names.is_empty(), "{names:?}");
}
