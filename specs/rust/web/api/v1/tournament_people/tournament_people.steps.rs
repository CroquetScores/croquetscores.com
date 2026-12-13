//! A tournament's scorers and managers made and taken off through the API
//! (`tournament_people.feature`), asked as the website's page or an app asks: a plain request,
//! signed in by a session, a key or neither, as the scenario chose. The TypeScript is
//! `specs/web/api/v1/tournament-people/tournamentPeople.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::{bare, listed_to_the_caller};
use crate::support::control::session_for;
use crate::support::http::client;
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

// What the website's own page lists, which is how a manager sees them.
#[when(regex = r#"^the (scorer|manager)s of "([^"]*)" are listed to the caller$"#)]
async fn the_people_are_listed(world: &mut WebWorld, part: String, tournament: String) {
    let path = people_at(world, &tournament, &part, "/api/site");
    listed_to_the_caller(world, &path, "The site would not list them.").await;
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
            .any(|each| each.get("name") == Some(&json!(format!("{name}x")))),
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
// finds the account to take off, since an account's id is not something a scenario knows.
async fn account_of(world: &WebWorld, part: &str, name: &str, tournament: &str) -> String {
    let path = people_at(world, tournament, part, "/api/site");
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
