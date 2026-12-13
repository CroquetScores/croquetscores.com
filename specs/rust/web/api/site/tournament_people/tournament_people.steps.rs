//! What a manager asks of the website's own interface for who scores and who manages a
//! tournament (`tournament_people.feature`). The TypeScript is
//! `specs/web/api/site/tournament-people/tournamentPeople.steps.ts`.
use cucumber::{then, when};
use serde_json::Value;

use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, bare};
use crate::support::world::WebWorld;

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

/// The names of the people listed, in the order they are listed.
fn names_in(listed: &[Value]) -> Vec<String> {
    listed
        .iter()
        .map(|each| each["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Whether `first` and `second` are both among `names`, and `first` comes before.
fn listed_before(names: &[String], first: &str, second: &str) {
    let one = names.iter().position(|each| each == first);
    let other = names.iter().position(|each| each == second);
    let (Some(one), Some(other)) = (one, other) else {
        panic!("Both are not listed: {}", names.join(", "));
    };
    assert!(one < other, "\"{first}\" is not before \"{second}\".");
}

// ---- The scorers

fn scorers_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "scorers")
}

#[when(expr = "the scorers of {string} are asked for")]
async fn the_scorers_of_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = format!("/api/site/tournaments/{}/scorers", bare(world, &tournament));
    asked_as_caller(world, &path).await;
}

#[when("the scorers of a tournament that is not there are asked for")]
async fn the_scorers_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    asked_as_caller(world, &format!("/api/site/tournaments/{NOBODY}/scorers")).await;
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

// ---- The managers

fn managers_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "managers")
}

fn manager_listed(world: &WebWorld, name: &str) -> Value {
    managers_of(world)
        .into_iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "the managers of {string} are asked for")]
async fn the_managers_of_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = format!(
        "/api/site/tournaments/{}/managers",
        bare(world, &tournament)
    );
    asked_as_caller(world, &path).await;
}

#[when("the managers of a tournament that is not there are asked for")]
async fn the_managers_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    asked_as_caller(world, &format!("/api/site/tournaments/{NOBODY}/managers")).await;
}

#[then(expr = "the managers listed hold {string}")]
async fn the_managers_listed_hold(world: &mut WebWorld, name: String) {
    manager_listed(world, &name);
}

#[then(expr = "the managers listed do not hold {string}")]
async fn the_managers_listed_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !managers_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is listed."
    );
}

#[then(expr = "the managers listed hold {string} before {string}")]
async fn the_managers_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    listed_before(&names_in(&managers_of(world)), &first, &second);
}

#[then(regex = r#"^the manager "([^"]*)" listed is (not )?the reader$"#)]
async fn the_manager_listed_is_the_reader(world: &mut WebWorld, name: String, not: String) {
    let manager = manager_listed(world, &name);
    assert_eq!(
        manager.get("isReader"),
        Some(&Value::Bool(not.is_empty())),
        "{manager}"
    );
}

#[then(regex = r"^the website says the reader may( not)? change the managers$")]
async fn the_website_says_the_reader_may_change_the_managers(world: &mut WebWorld, not: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("mayChange"),
        Some(&Value::Bool(not.is_empty())),
        "{}",
        answer.body
    );
}

#[then(expr = "the manager {string} listed has no email address said")]
async fn the_manager_listed_has_no_email_address_said(world: &mut WebWorld, name: String) {
    let manager = manager_listed(world, &name);
    assert_eq!(manager.get("emailAddress"), None, "{manager}");
}

#[then(expr = "the manager {string} listed has the email address {string}")]
async fn the_manager_listed_has_the_email_address(
    world: &mut WebWorld,
    name: String,
    email_address: String,
) {
    let manager = manager_listed(world, &name);
    assert_eq!(
        manager.get("emailAddress"),
        Some(&Value::String(email_address)),
        "{manager}"
    );
}
