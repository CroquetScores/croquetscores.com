//! What is done to team players by asking (`team_player_actions.feature`), asked as the website's
//! page or an app asks: a plain request with no body, signed in by a session, a key or neither, as
//! the scenario chose. The TypeScript is
//! `specs/web/api/v1/team-player-actions/teamPlayerActions.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::world::WebWorld;

fn action_of(what: &str) -> &'static str {
    match what {
        "moved up" => "up",
        "moved down" => "down",
        "archived" => "archive",
        "restored" => "restore",
        other => panic!("{other} is not something done to a team player."),
    }
}

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

// Each part of the address by the part of its id after its kind.
fn address_of(
    world: &WebWorld,
    name: &str,
    team_name: &str,
    tournament: &str,
    action: &str,
    api: &str,
) -> String {
    let team = world
        .teams
        .get(&within(tournament, team_name))
        .unwrap_or_else(|| panic!("No team called {team_name}."));
    let id = world
        .team_players
        .get(&within(tournament, name))
        .unwrap_or_else(|| panic!("No team player called {name}."));
    format!(
        "{api}/tournaments/{}/teams/{}/players/{}/{action}",
        bare(world, tournament),
        part_of(&team.id),
        part_of(id)
    )
}

#[given(
    regex = r#"^the team player "([^"]*)" of the team "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
#[when(
    regex = r#"^the team player "([^"]*)" of the team "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored)$"#
)]
async fn the_team_player_is_acted_on(
    world: &mut WebWorld,
    name: String,
    team_name: String,
    tournament: String,
    what: String,
) {
    let path = address_of(
        world,
        &name,
        &team_name,
        &tournament,
        action_of(&what),
        "/api/v1",
    );
    told(world, Method::POST, &path, None).await;
}

#[given(
    regex = r#"^the team player "([^"]*)" of the team "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored) at the address it was at$"#
)]
#[when(
    regex = r#"^the team player "([^"]*)" of the team "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored) at the address it was at$"#
)]
async fn the_team_player_is_acted_on_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    team_name: String,
    tournament: String,
    what: String,
) {
    let path = address_of(
        world,
        &name,
        &team_name,
        &tournament,
        action_of(&what),
        "/api/site",
    );
    told(world, Method::POST, &path, None).await;
}

fn listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("players")
        .and_then(Value::as_array)
        .expect("The site listed no players.")
}

#[then(expr = "the first team player the site lists is {string}")]
async fn the_first_team_player_listed_is(world: &mut WebWorld, name: String) {
    assert_eq!(
        listed(world).first().and_then(|first| first.get("name")),
        Some(&json!(name))
    );
}

#[then(regex = r#"^the site lists the team player "([^"]*)" as (archived|not archived)$"#)]
async fn the_site_lists_the_team_player_as(world: &mut WebWorld, name: String, state: String) {
    let found = listed(world)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
        .unwrap_or_else(|| panic!("{name} is not listed."));
    assert_eq!(found.get("archived"), Some(&json!(state == "archived")));
}
