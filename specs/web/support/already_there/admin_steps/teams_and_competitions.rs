//! What the admin's scenarios say is already there, in `support/already_there/admin_steps.rs`: its
//! teams, and its competitions.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::running::kept::kept_of;
use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::{Map, Value, json};

use super::{competition_of, player_in, surely, team_of, told, tournament_for};

#[given(expr = "{string} has moved the team {string} in {string} up")]
async fn has_moved_the_team_up(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the team",
        "/tournaments/teams/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "team": surely(team_of(&kept, &tournament, &team)).id,
            "direction": "up",
        }),
    )
    .await;
}

async fn to_team_player(
    world: &WebWorld,
    path: &str,
    manager: &str,
    player: &str,
    team: &str,
    tournament: &str,
    more: Value,
) {
    let kept = kept_of(world, tournament).await;
    let found = surely(team_of(&kept, tournament, team));
    let who = found
        .players
        .iter()
        .find(|each| each.name == player)
        .unwrap_or_else(|| panic!("{team} has no player {player}."));
    let mut body = Map::new();
    body.insert("manager".to_owned(), json!(manager));
    body.insert("tournament".to_owned(), json!(kept.id));
    body.insert("team".to_owned(), json!(found.id));
    body.insert("player".to_owned(), json!(who.id));
    if let Value::Object(more) = more {
        body.extend(more);
    }
    told("change the team's player", path, Value::Object(body)).await;
}

#[given(expr = "{string} has moved the player {string} of the team {string} of {string} up")]
async fn has_moved_the_player_of_the_team_up(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/move",
        &manager,
        &player,
        &team,
        &tournament,
        json!({ "direction": "up" }),
    )
    .await;
}

#[given(expr = "{string} has archived the player {string} of the team {string} of {string}")]
async fn has_archived_the_player_of_the_team(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/archive",
        &manager,
        &player,
        &team,
        &tournament,
        json!({}),
    )
    .await;
}

#[given(
    expr = "{string} has renamed the player {string} of the team {string} of {string} to {string}"
)]
async fn has_renamed_the_player_of_the_team(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
    renamed: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/update",
        &manager,
        &player,
        &team,
        &tournament,
        json!({ "details": { "name": renamed } }),
    )
    .await;
}

#[given(expr = "{string} has moved the competition {string} in {string} up")]
async fn has_moved_the_competition_up(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the competition",
        "/tournaments/competitions/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "competition": surely(competition_of(&kept, &tournament, &competition)).id,
            "direction": "up",
        }),
    )
    .await;
}

#[given(
    expr = "{string} has added the losers knockout {string} to {string} for the losers of the {word} round of {string}"
)]
async fn has_added_the_losers_knockout(
    world: &mut WebWorld,
    manager: String,
    name: String,
    tournament: String,
    round: String,
    from: String,
) {
    let kept = kept_of(world, &tournament).await;
    let id = told(
        "add the losers knockout",
        "/tournaments/losers-knockouts",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "name": name,
            "from": surely(competition_of(&kept, &tournament, &from)).id,
            "round": ordinal(&round),
        }),
    )
    .await
    .expect("The site gave the losers knockout no id.");
    world
        .competitions
        .insert(format!("{tournament}\u{0}{name}"), id);
}

#[given(expr = "{string} has removed the player {string} from {string} of {string}")]
async fn has_removed_the_player_from(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let found = surely(player_in(world, &tournament, &competition, &player).await);
    told(
        "remove the player",
        "/competitions/players/remove",
        json!({
            "manager": manager,
            "tournament": tournament_for(world, &tournament).id,
            "competition": found.competition,
            "player": found.id,
        }),
    )
    .await;
}
