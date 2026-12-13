//! Several players entered in a competition through the website's own interface
//! (`competition_players.feature`), asked as the Add Players dialog asks: a plain request with the
//! session the manager holds. The TypeScript is
//! `specs/web/api/site/competition-players/competitionPlayers.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{answered, bare, told};
use crate::support::world::WebWorld;

fn part_of(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, part)| part)
}

/// The players the scenario has chosen so far, kept beside the world rather than on it, which
/// every scenario in `specs/rust/web` shares.
#[derive(Debug, Default)]
struct Chosen(Vec<String>);

#[given(expr = "the player {string} is chosen")]
async fn the_player_is_chosen(world: &mut WebWorld, player: String) {
    world.kept_mut::<Chosen>().0.push(player);
}

#[given(expr = "the chosen players are put into {string} of {string} from the website")]
#[when(expr = "the chosen players are put into {string} of {string} from the website")]
async fn the_chosen_players_are_put_into(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let competition_id = world
        .competitions
        .get(&within(&tournament, &competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."))
        .clone();
    let chosen = world
        .kept::<Chosen>()
        .map_or_else(Vec::new, |Chosen(names)| names.clone());
    let players: Vec<String> = chosen
        .iter()
        .map(|name| {
            let id = world
                .players
                .get(&within(&tournament, name))
                .unwrap_or_else(|| panic!("No player called {name} in {tournament}."));
            part_of(id).to_owned()
        })
        .collect();
    let path = format!(
        "/api/site/tournaments/{}/competitions/{}/players/many",
        bare(world, &tournament),
        part_of(&competition_id)
    );
    told(
        world,
        Method::POST,
        &path,
        Some(json!({ "players": players })),
    )
    .await;
}

#[then("the API says the ids of two players in the competition")]
async fn the_api_says_the_ids_of_two_players(world: &mut WebWorld) {
    let answer = answered(world);
    assert!(
        answer
            .field("ids")
            .and_then(Value::as_array)
            .is_some_and(|ids| ids.len() == 2),
        "{}",
        answer.body
    );
}
