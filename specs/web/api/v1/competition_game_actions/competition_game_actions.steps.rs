//! What is done to a competition's game by asking (`competition_game_actions.feature`), asked as the
//! website's page or an app asks: a plain request with no body, signed in by a session, a key or
//! neither, as the scenario chose. The TypeScript was
//! `specs/web/api/v1/competition-game-actions/competitionGameActions.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::Value;

use crate::api_v1_api_of_apps::told;
use crate::api_v1_competition_games_competition_games::{game_at, games_listed};
use crate::support::world::WebWorld;

fn action_of(what: &str) -> &'static str {
    match what {
        "moved up" => "up",
        "moved down" => "down",
        "archived" => "archive",
        "restored" => "restore",
        "withdrawn" => "withdraw",
        "taken back into the competition" => "unwithdraw",
        _ => unreachable!("the step's pattern allows no other"),
    }
}

#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored|withdrawn|taken back into the competition)$"#
)]
#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored|withdrawn|taken back into the competition)$"#
)]
async fn the_game_is(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let path = format!(
        "{}/{}",
        game_at(world, &winner, &loser, &competition, &tournament, "/api/v1"),
        action_of(&what)
    );
    told(world, Method::POST, &path, None).await;
}

#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved up|moved down|archived|restored|withdrawn|taken back into the competition) at the address it was at$"#
)]
async fn the_game_is_at_the_address_it_was_at(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let path = format!(
        "{}/{}",
        game_at(
            world,
            &winner,
            &loser,
            &competition,
            &tournament,
            "/api/site"
        ),
        action_of(&what)
    );
    told(world, Method::POST, &path, None).await;
}

#[then(regex = r"^the site lists the game as (archived|not archived|withdrawn|not withdrawn)$")]
async fn the_site_lists_the_game_as(world: &mut WebWorld, state: String) {
    let field = if state.ends_with("archived") {
        "archived"
    } else {
        "withdrawn"
    };
    let found = games_listed(world).first().and_then(|game| game.get(field));
    assert_eq!(found, Some(&Value::Bool(!state.starts_with("not "))));
}
