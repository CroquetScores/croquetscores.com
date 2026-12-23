//! What a manager or a world ranking officer changes of a team's player through the website's own
//! interface: the name the world rankings know them by (`tournament_teams.feature`).
use cucumber::{given, when};
use reqwest::Method;
use serde_json::json;

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::told;
use crate::api_v1_permissions_permissions::bare;
use crate::support::browsing::ids::part_of;
use crate::support::on_pages::world_ranking_players::TieToSet;
use crate::support::world::WebWorld;

fn where_at(world: &WebWorld, tournament: &str) -> String {
    format!("/api/site/tournaments/{}", bare(world, tournament))
}

fn team_part(world: &WebWorld, tournament: &str, team: &str) -> String {
    let team = world
        .teams
        .get(&within(tournament, team))
        .unwrap_or_else(|| panic!("No team called {team} in {tournament}."));
    part_of(&team.id).to_owned()
}

fn team_player_part(world: &WebWorld, tournament: &str, player: &str) -> String {
    let id = world
        .team_players
        .get(&within(tournament, player))
        .unwrap_or_else(|| panic!("No team player called {player}."));
    part_of(id).to_owned()
}

/// The world ranking name the scenario said to set.
struct RankingName(String);

#[given(expr = "the world ranking name to set for a team's player is {string}")]
async fn the_world_ranking_name_to_set_is(world: &mut WebWorld, name: String) {
    world.keep(RankingName(name));
}

#[given(
    expr = "the world ranking name of the team's player {string} of {string} in {string} is changed"
)]
#[when(
    expr = "the world ranking name of the team's player {string} of {string} in {string} is changed"
)]
async fn the_world_ranking_name_is_changed(
    world: &mut WebWorld,
    player: String,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/teams/{}/players/{}/world-ranking-name",
        where_at(world, &tournament),
        team_part(world, &tournament, &team),
        team_player_part(world, &tournament, &player)
    );
    let name = world
        .kept::<RankingName>()
        .map_or_else(String::new, |RankingName(name)| name.clone());
    let mut said = json!({ "worldRankingName": name });
    if let Some(TieToSet(id)) = world.kept::<TieToSet>() {
        said["worldRankingPlayerId"] = json!(id);
    }
    told(world, Method::PUT, &path, Some(said)).await;
}
