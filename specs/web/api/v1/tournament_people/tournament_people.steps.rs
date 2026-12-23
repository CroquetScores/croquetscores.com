//! A tournament's scorers and managers made and taken off, and its scorers listed, through the API
//! (`tournament_people.feature`), asked as the website's page or an app asks: a plain request,
//! signed in by a session, a key or neither, as the scenario chose.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_as_caller::{list_of, listed_before, names_in};
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::asking::http::client;
use crate::support::running::control::session_for;
use crate::support::world::WebWorld;

// The part is "scorer" or "manager", as the patterns allow.
fn people_at(world: &WebWorld, tournament: &str, part: &str, api: &str) -> String {
    format!("{api}/tournaments/{}/{part}s", bare(world, tournament))
}

#[given(regex = r#"^"([^"]*)" is made a (scorer|manager) of "([^"]*)"$"#)]
#[when(regex = r#"^"([^"]*)" is made a (scorer|manager) of "([^"]*)"$"#)]
async fn is_made_a_part_of(
    world: &mut WebWorld,
    email_address: String,
    part: String,
    tournament: String,
) {
    let path = people_at(world, &tournament, &part, "/api/v1");
    let body = json!({ "emailAddress": email_address });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(regex = r#"^"([^"]*)" is made a (scorer|manager) of "([^"]*)" at the address it was at$"#)]
async fn is_made_a_part_of_at_the_old_address(
    world: &mut WebWorld,
    email_address: String,
    part: String,
    tournament: String,
) {
    let path = people_at(world, &tournament, &part, "/api/site");
    let body = json!({ "emailAddress": email_address });
    told(world, Method::POST, &path, Some(body)).await;
}

// What the website's own page lists, which is how a manager sees them: the scorers through the API,
// and the managers through the website's own interface, which alone lists them.
#[when(regex = r#"^the (scorer|manager)s of "([^"]*)" are listed to the caller$"#)]
async fn the_people_are_listed(world: &mut WebWorld, part: String, tournament: String) {
    let api = if part == "scorer" {
        "/api/v1"
    } else {
        "/api/site"
    };
    let path = people_at(world, &tournament, &part, api);
    listed_to_the_caller(world, &path, "The site would not list them.").await;
}

// ---- The scorers listed

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn scorers_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "scorers")
}

#[when(expr = "the scorers of {string} are asked for")]
async fn the_scorers_of_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = people_at(world, &tournament, "scorer", "/api/v1");
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "the scorers of {string} are asked for at the address they were at")]
async fn the_scorers_of_are_asked_for_at_the_old_address(world: &mut WebWorld, tournament: String) {
    let path = people_at(world, &tournament, "scorer", "/api/site");
    told(world, Method::GET, &path, None).await;
}

#[when("the scorers of a tournament that is not there are asked for")]
async fn the_scorers_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    let path = format!("/api/v1/tournaments/{NOBODY}/scorers");
    told(world, Method::GET, &path, None).await;
}

#[then(expr = "the scorers listed hold {string}")]
async fn the_scorers_listed_hold(world: &mut WebWorld, name: String) {
    assert!(
        scorers_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is not listed."
    );
}

#[then(expr = "the scorers listed do not hold {string}")]
async fn the_scorers_listed_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !scorers_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is listed."
    );
}

#[then(expr = "the scorers listed hold {string} before {string}")]
async fn the_scorers_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    listed_before(&names_in(&scorers_of(world)), &first, &second);
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    let body = &answered(world).body;
    body.get("scorers")
        .filter(|scorers| !scorers.is_null())
        .or_else(|| body.get("managers"))
        .and_then(Value::as_array)
        .expect("The site listed nobody.")
}

#[then(expr = "the site lists the person {string}")]
async fn the_site_lists_the_person(world: &mut WebWorld, name: String) {
    assert!(
        listed(world)
            .iter()
            .any(|each| each.get("name") == Some(&json!(name))),
        "{name} is not listed."
    );
}

#[then(expr = "the site does not list the person {string}")]
async fn the_site_does_not_list_the_person(world: &mut WebWorld, name: String) {
    assert!(
        !listed(world)
            .iter()
            .any(|each| each.get("name") == Some(&json!(name))),
        "{name} is listed."
    );
}

// Who is on the tournament is read as the website's own page reads it, which is where a scenario
// finds the account to take off, since an account's id is not something a scenario knows: the
// scorers from the API, and the managers from the website's own interface, which alone lists them.
async fn account_of(world: &WebWorld, part: &str, name: &str, tournament: &str) -> String {
    let api = if part == "scorer" {
        "/api/v1"
    } else {
        "/api/site"
    };
    let path = people_at(world, tournament, part, api);
    let answer = client()
        .get(format!("{}{path}", world.base_url))
        .header(
            "cookie",
            format!("session={}", session_for("organiser@example.com").await),
        )
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let text = answer.text().await.unwrap_or_default();
    let listing: Value = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("{path} answered {text}, not JSON ({failure})"));
    let id = listing
        .get(format!("{part}s"))
        .and_then(Value::as_array)
        .and_then(|people| {
            people
                .iter()
                .find(|each| each.get("name") == Some(&json!(name)))
        })
        .and_then(|found| found.get("id"))
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{name} is not a {part}."));
    id.split_once('/').map_or(id, |(_, part)| part).to_owned()
}

#[given(regex = r#"^the (scorer|manager) "([^"]*)" is taken off "([^"]*)"$"#)]
#[when(regex = r#"^the (scorer|manager) "([^"]*)" is taken off "([^"]*)"$"#)]
async fn is_taken_off(world: &mut WebWorld, part: String, name: String, tournament: String) {
    let account = account_of(world, &part, &name, &tournament).await;
    let path = format!(
        "{}/{account}/remove",
        people_at(world, &tournament, &part, "/api/v1")
    );
    told(world, Method::POST, &path, None).await;
}

#[when(
    regex = r#"^the (scorer|manager) "([^"]*)" is taken off "([^"]*)" at the address it was at$"#
)]
async fn is_taken_off_at_the_old_address(
    world: &mut WebWorld,
    part: String,
    name: String,
    tournament: String,
) {
    let account = account_of(world, &part, &name, &tournament).await;
    let path = format!(
        "{}/{account}/remove",
        people_at(world, &tournament, &part, "/api/site")
    );
    told(world, Method::POST, &path, None).await;
}
