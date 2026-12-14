//! A competition added through the API (`add_competition.feature`), asked as the website's dialog or
//! an app asks: a plain request, signed in by a session, a key or neither, as the scenario chose.
//! The TypeScript was `specs/web/api/v1/add-competition/addCompetition.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, said_as_text, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::world::WebWorld;

// What each kind is when the scenario says nothing else of its shape, which is what the
// competition dialog sends for the smallest of each.
fn shape_of(kind: &str, name: &str) -> Value {
    match kind {
        "knockout" => json!({ "name": name, "kind": "knockout", "places": 4, "rounds": [1, 1] }),
        "Swiss" => json!({ "name": name, "kind": "swiss", "bestOf": 1 }),
        _ => json!({ "name": name, "kind": "block", "bestOf": 1, "rounds": 1 }),
    }
}

fn competitions_of(world: &WebWorld, tournament: &str) -> String {
    format!(
        "/api/v1/tournaments/{}/competitions",
        bare(world, tournament)
    )
}

#[given(regex = r#"^the (block|Swiss|knockout) "([^"]*)" is added to "([^"]*)"$"#)]
#[when(regex = r#"^the (block|Swiss|knockout) "([^"]*)" is added to "([^"]*)"$"#)]
async fn is_added_to(world: &mut WebWorld, kind: String, name: String, tournament: String) {
    let path = competitions_of(world, &tournament);
    let answer = told(world, Method::POST, &path, Some(shape_of(&kind, &name))).await;
    // Known by its name within its tournament, as the competitions a scenario says are already
    // there are, so that what asks about it can name it.
    if answer.status == 201 {
        world
            .competitions
            .insert(within(&tournament, &name), said_as_text(answer.field("id")));
        world.last_tournament = Some(tournament);
    }
}

#[when(
    regex = r#"^the (block|Swiss|knockout) "([^"]*)" is added to "([^"]*)" at the address it was at$"#
)]
async fn is_added_at_the_address_it_was_at(
    world: &mut WebWorld,
    kind: String,
    name: String,
    tournament: String,
) {
    let path = format!(
        "/api/site/tournaments/{}/competitions",
        bare(world, &tournament)
    );
    told(world, Method::POST, &path, Some(shape_of(&kind, &name))).await;
}

#[then("the API says the id of the competition")]
async fn the_api_says_the_id_of_the_competition(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("competition/"), "{id}");
}
