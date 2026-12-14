//! What is done to a tournament by asking (`tournament_actions.feature`), asked as the website's
//! page or an app asks: a plain request with no body, signed in by a session, a key or neither, as
//! the scenario chose. The TypeScript was
//! `specs/web/api/v1/tournament-actions/tournamentActions.steps.ts`.
use cucumber::{given, when};
use reqwest::Method;
use serde_json::json;

use crate::api_v1_api_of_apps::told;
use crate::api_v1_permissions_permissions::bare;
use crate::support::world::WebWorld;

// The tournament by the part of its id after "tournament/".
fn address_of(world: &WebWorld, name: &str, action: &str) -> String {
    format!("/api/v1/tournaments/{}/{action}", bare(world, name))
}

fn action_of(done: &str) -> &'static str {
    if done == "archived" {
        "archive"
    } else {
        "restore"
    }
}

#[given(regex = r#"^the tournament "([^"]*)" is (archived|restored)$"#)]
#[when(regex = r#"^the tournament "([^"]*)" is (archived|restored)$"#)]
async fn the_tournament_is_archived_or_restored(world: &mut WebWorld, name: String, done: String) {
    let path = address_of(world, &name, action_of(&done));
    told(world, Method::POST, &path, None).await;
}

#[when("a tournament with a malformed id is archived")]
async fn a_tournament_with_a_malformed_id_is_archived(world: &mut WebWorld) {
    told(
        world,
        Method::POST,
        "/api/v1/tournaments/not-a-tournament/archive",
        None,
    )
    .await;
}

#[when(regex = r#"^the tournament "([^"]*)" is (archived|restored) at the address it was at$"#)]
async fn the_tournament_is_archived_or_restored_at_the_old_address(
    world: &mut WebWorld,
    name: String,
    done: String,
) {
    let path = format!(
        "/api/site/tournaments/{}/{}",
        bare(world, &name),
        action_of(&done)
    );
    told(world, Method::POST, &path, None).await;
}

// Asked where the website's own pages ask them, which an app is not offered
// (`administrator_actions.feature` has them where they are).
#[when(expr = "the notable status of the tournament {string} is removed through the API")]
async fn the_notable_status_is_removed(world: &mut WebWorld, name: String) {
    let path = address_of(world, &name, "remove-notable-status");
    told(world, Method::POST, &path, None).await;
}

#[when(expr = "the tournament {string} is deleted through the API")]
async fn the_tournament_is_deleted(world: &mut WebWorld, name: String) {
    let path = address_of(world, &name, "delete");
    let body = json!({ "message": "This was a test.", "archive": true });
    told(world, Method::POST, &path, Some(body)).await;
}
