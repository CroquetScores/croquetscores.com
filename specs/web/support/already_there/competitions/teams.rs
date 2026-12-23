//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: the teams of a tournament.

use super::super::super::world::{MadeTeam, WebWorld};
use cucumber::given;
use serde_json::{Map, Value, json};

use super::{made, made_id, object, tournament_of, within};

#[given(expr = "the team is to be known for short as {string}")]
async fn the_team_is_to_be_known_for_short_as(world: &mut WebWorld, short_name: String) {
    world
        .of_the_next_team
        .insert("shortName".to_owned(), json!(short_name));
}

#[given(expr = "the team is to fly the flag {string}")]
async fn the_team_is_to_fly_the_flag(world: &mut WebWorld, flag: String) {
    world
        .of_the_next_team
        .insert("flag".to_owned(), json!(flag));
}

// A team called for short by the first three letters of its name, until the scenario says
// otherwise.
#[given(expr = "{string} has added the team {string} to {string}")]
async fn has_added_the_team_to(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let short_name = world
        .of_the_next_team
        .get("shortName")
        .and_then(Value::as_str)
        .map_or_else(
            // The first three of its UTF-16 code units, as JavaScript's `slice` takes them.
            || {
                String::from_utf16_lossy(&team.encode_utf16().take(3).collect::<Vec<_>>())
                    .to_uppercase()
            },
            str::to_owned,
        );
    let mut details = world.of_the_next_team.clone();
    details.insert("name".to_owned(), json!(team));
    details.insert("shortName".to_owned(), json!(short_name));
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": details,
    });
    let id = made_id("add the team", "/tournaments/teams", body).await;
    world.of_the_next_team = Map::new();
    world
        .teams
        .insert(within(&tournament, &team), MadeTeam { id, short_name });
}

/// The team the scenario added to `tournament` and called `team`.
///
/// # Panics
///
/// Where it added none called that.
pub fn team_of(world: &WebWorld, tournament: &str, team: &str) -> MadeTeam {
    world
        .teams
        .get(&within(tournament, team))
        .cloned()
        .unwrap_or_else(|| panic!("There is no team called {team} in {tournament}."))
}

#[given(expr = "{string} has added the player {string} to the team {string} of {string}")]
async fn has_added_the_player_to_the_team_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    let mut details = object(json!({ "name": player }));
    for field in ["worldRankingName", "worldRankingPlayerId"] {
        if let Some(value) = world.of_the_next_player.get(field) {
            details.insert(field.to_owned(), value.clone());
        }
    }
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": team_of(world, &tournament, &team).id,
        "player": details,
    });
    let id = made_id(
        "add the player to the team",
        "/tournaments/teams/players",
        body,
    )
    .await;
    world.team_players.insert(within(&tournament, &player), id);
}

#[given(expr = "{string} has archived the team {string} in {string}")]
async fn has_archived_the_team_in(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": team_of(world, &tournament, &team).id,
    });
    made("archive the team", "/tournaments/teams/archive", body).await;
}

#[given(expr = "{string} has given the team {string} of {string} the short name {string}")]
async fn has_given_the_team_of_the_short_name(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
    short_name: String,
) {
    let found = team_of(world, &tournament, &team);
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": found.id,
        "details": { "name": team, "shortName": short_name },
    });
    made("change the team", "/tournaments/teams/update", body).await;
    if let Some(kept) = world.teams.get_mut(&within(&tournament, &team)) {
        kept.short_name = short_name;
    }
}
