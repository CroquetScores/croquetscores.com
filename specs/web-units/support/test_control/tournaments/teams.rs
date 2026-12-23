//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: the teams, their players and their tests.

use super::super::{
    MANAGER, TEAM_PLAYERS, TEAM_PLAYERS_ARCHIVED, TEAM_PLAYERS_MOVED, TEAM_PLAYERS_UPDATED, TEAMS,
    TEAMS_ARCHIVED, TEAMS_MOVED, TEAMS_UPDATED, TESTS, TESTS_UPDATED, TestControlSite,
    answered_with, controlled, the_team, the_tournament, told_id,
};
use axum::http::StatusCode;
use cucumber::{given, when};
use serde_json::{Value, json};

/// Has the control add the teams `first` and `second`, each short named by the first three letters
/// of its name, and keeps each by its name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// team's id in JSON.
#[given(expr = "the teams {string} and {string} are added through the control")]
#[when(expr = "the teams {string} and {string} are added through the control")]
async fn the_teams_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let short_name: String = name.chars().take(3).collect::<String>().to_uppercase();
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "team": { "name": name, "shortName": short_name },
        });
        controlled(world, TEAMS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.teams.push((name, id));
    }
}

/// Has the control add a player to the team `team`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[when(expr = "a player is added to the team {string} through the control")]
async fn a_player_is_added_to_the_team(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "player": { "name": "Kim Keeper" },
    });
    controlled(world, TEAM_PLAYERS, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Has the control add the players `first` and `second` to the team `team`, and keeps each by its
/// name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// player's id in JSON.
#[given(
    expr = "the players {string} and {string} are added to the team {string} through the control"
)]
async fn the_players_are_added_to_the_team(
    world: &mut TestControlSite,
    first: String,
    second: String,
    team: String,
) {
    for name in [first, second] {
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "team": the_team(world, &team),
            "player": { "name": name },
        });
        controlled(world, TEAM_PLAYERS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.team_players.insert(name, id);
    }
}

/// Added with one expected match, and then given `expected` of them, both held to have been done.
///
/// # Panics
///
/// Where two teams were not added, no site was started, the control's answer to adding the test is
/// not `201 Created` telling its id in JSON, or its answer to changing it is not `200 OK`.
#[when(
    expr = "a test between the two teams is added and given {int} expected matches through the control"
)]
async fn a_test_is_added_and_changed(world: &mut TestControlSite, expected: u32) {
    let teams: Vec<String> = world.teams.iter().map(|(_, id)| id.clone()).collect();
    let [first, second, ..] = teams.as_slice() else {
        panic!("Two teams were not added.");
    };
    let mut test = json!({
        "firstTeam": first,
        "secondTeam": second,
        "starts": "2026-10-03",
        "finishes": "2026-10-03",
        "expectedMatches": 1,
        "bestOf": 1,
    });
    let body = json!({ "manager": MANAGER, "tournament": the_tournament(world), "test": test });
    controlled(world, TESTS, body).await;
    answered_with(world, StatusCode::CREATED);
    let id = told_id(world);
    test["expectedMatches"] = Value::from(expected);
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "id": id,
        "test": test,
    });
    controlled(world, TESTS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control give the team `team` the short name `short`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the team {string} is given the short name {string} through the control")]
async fn the_team_is_given_a_short_name(world: &mut TestControlSite, team: String, short: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "details": { "name": team, "shortName": short },
    });
    controlled(world, TEAMS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to archive the team `team`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "the team {string} is archived through the control")]
async fn the_team_is_archived(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
    });
    controlled(world, TEAMS_ARCHIVED, body).await;
}

/// Has the control move the team `team` up, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the team {string} is moved up through the control")]
async fn the_team_is_moved_up(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "direction": "up",
    });
    controlled(world, TEAMS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control move the player `player` of the team `team` up, and checks that it did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the player {string} of the team {string} is moved up through the control")]
async fn the_team_player_is_moved_up(world: &mut TestControlSite, player: String, team: String) {
    let more = json!({ "direction": "up" });
    to_a_team_player(world, TEAM_PLAYERS_MOVED, &team, &player, more).await;
}

/// Has the control rename the player `player` of the team `team` to `renamed`, and checks that it
/// did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(
    expr = "the player {string} of the team {string} is renamed to {string} through the control"
)]
async fn the_team_player_is_renamed(
    world: &mut TestControlSite,
    player: String,
    team: String,
    renamed: String,
) {
    let more = json!({ "details": { "name": renamed } });
    to_a_team_player(world, TEAM_PLAYERS_UPDATED, &team, &player, more).await;
}

/// Has the control archive the player `player` of the team `team`, and checks that it did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the player {string} of the team {string} is archived through the control")]
async fn the_team_player_is_archived(world: &mut TestControlSite, player: String, team: String) {
    to_a_team_player(world, TEAM_PLAYERS_ARCHIVED, &team, &player, json!({})).await;
}

/// The team's player called `player` changed at `path` as `more` says, held to have been changed.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
async fn to_a_team_player(
    world: &mut TestControlSite,
    path: &str,
    team: &str,
    player: &str,
    more: Value,
) {
    let mut body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, team),
        "player": world.team_players.get(player).cloned(),
    });
    if let (Value::Object(body), Value::Object(more)) = (&mut body, more) {
        body.extend(more);
    }
    controlled(world, path, body).await;
    answered_with(world, StatusCode::OK);
}
