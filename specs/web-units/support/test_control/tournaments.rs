//! The steps of `test_control.feature` that give the site tournaments and what they hold: blocks,
//! players, games, teams, tests, knockouts, managers, scorers and notes, and what the control tells
//! of them.

use axum::http::StatusCode;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::{
    BLOCKS, CARRIED_FORWARD, COMPETITIONS_ARCHIVED, COMPETITIONS_KEPT, COMPETITIONS_MOVED,
    COMPETITIONS_RESTORED, ENTERED, ENTERED_MOVED, GAMES, GAMES_ARCHIVED, GAMES_WITHDRAWN,
    KNOCKOUTS, LOSERS_KNOCKOUTS, MANAGER, MANAGERS, NOTES, NOTES_DELETED, NOTES_EDITED, NOTES_KEPT,
    PAIRS, PLAYERS, PLAYERS_ANONYMISED, PLAYERS_ARCHIVED, PLAYERS_MOVED, PLAYERS_UPDATED, Played,
    REMOVED, SCORERS, SWISSES, TEAM_PLAYERS, TEAM_PLAYERS_ARCHIVED, TEAM_PLAYERS_MOVED,
    TEAM_PLAYERS_UPDATED, TEAMS, TEAMS_ARCHIVED, TEAMS_MOVED, TEAMS_UPDATED, TESTS, TESTS_UPDATED,
    TOURNAMENTS, TOURNAMENTS_KEPT, TestControlSite, WITHDRAWN, WORLD_RANKING_NAMES,
    a_tournament_of, answered_with, asked_of_the_control, controlled, in_the_block,
    in_the_tournament, read_whole, the_block, the_team, the_tournament, the_tournaments_page,
    told_id, with_the_field,
};

// Asserted, since what is added to the tournament after is added to this one.
/// Has the control make a golf croquet tournament called `name` with `manager` its manager, and
/// keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a golf croquet tournament called {string} through the control"
)]
async fn a_golf_croquet_tournament_is_made(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    tournament_of(world, &manager, a_tournament_of(&name, "gc", "Standard")).await;
}

/// Has the control make a tournament called `name`, played by teams, with `manager` its manager,
/// and keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a tournament called {string} played by teams through the control"
)]
async fn a_tournament_of_teams_is_made(world: &mut TestControlSite, manager: String, name: String) {
    tournament_of(world, &manager, a_tournament_of(&name, "ac", "Teams")).await;
}

/// A tournament made as `tournament` says, for `manager`, and held to have been made.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the tournament's
/// id and address in JSON.
async fn tournament_of(world: &mut TestControlSite, manager: &str, tournament: Value) {
    let body = json!({ "manager": manager, "tournament": tournament });
    controlled(world, TOURNAMENTS, body).await;
    answered_with(world, StatusCode::CREATED);
    let made = read_whole(world);
    world.tournament = Some(made["id"].as_str().expect("an id told").to_owned());
    world.address = Some(
        made["address"]
            .as_str()
            .expect("an address told")
            .to_owned(),
    );
}

// Not asserted, since whether it was added is the scenario's own Then, and named by no tournament
// where none was made.
/// Asks the control to add the block `name` to the tournament, and keeps the block where it was
/// added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the block was added without telling its
/// id in JSON.
#[given(expr = "the block {string} is added to the tournament through the control")]
#[when(expr = "the block {string} is added to the tournament through the control")]
async fn the_block_is_added(world: &mut TestControlSite, name: String) {
    let tournament = world
        .tournament
        .clone()
        .unwrap_or_else(|| "no-tournament".to_owned());
    let body = json!({ "manager": MANAGER, "tournament": tournament, "name": name });
    controlled(world, BLOCKS, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.block = Some(told_id(world));
    }
}

/// Has the control add the block `name`, played as Advantage, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} played as Advantage is added to the tournament through the control"
)]
async fn the_block_played_as_advantage_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "advantage": true })).await;
}

/// Has the control add the block `name`, with draws allowed, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} with draws allowed is added to the tournament through the control"
)]
async fn the_block_with_draws_allowed_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "drawsAllowed": true })).await;
}

/// A block called `name` played by the rules `rules` says, held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the block's id
/// in JSON.
async fn a_block_by_its_rules(world: &mut TestControlSite, name: &str, rules: Value) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": name,
        "rules": rules,
    });
    controlled(world, BLOCKS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

/// Has the control add the blocks `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// block's id in JSON.
#[given(expr = "the blocks {string} and {string} are added through the control")]
async fn the_blocks_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let body = json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": name });
        controlled(world, BLOCKS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.blocks.insert(name, id);
    }
}

/// Has the control move the block `name` up, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the block {string} is moved up through the control")]
async fn the_block_is_moved_up(world: &mut TestControlSite, name: String) {
    let competition = world.blocks.get(&name).cloned();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": competition,
        "direction": "up",
    });
    controlled(world, COMPETITIONS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Each added to the tournament and entered in the block, and held to have been both.
///
/// # Panics
///
/// Where no site was started, or the control's answer to adding or entering either player is not
/// `201 Created` telling an id in JSON.
#[given(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
#[when(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
async fn the_players_are_added_and_entered(
    world: &mut TestControlSite,
    first: String,
    second: String,
) {
    for name in [first, second] {
        let tournament_player = a_player_is_added(world, &name).await;
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "competition": the_block(world),
            "player": tournament_player,
        });
        controlled(world, ENTERED, body).await;
        answered_with(world, StatusCode::CREATED);
        let entered = told_id(world);
        world.players.insert(
            name,
            Played {
                tournament: tournament_player,
                entered: Some(entered),
            },
        );
    }
}

/// Has the control add the players `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// As `a_player_is_added` does: where no site was started, or the control's answer is not
/// `201 Created` telling the player's id.
#[given(expr = "the players {string} and {string} are added through the control")]
async fn the_players_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let tournament = a_player_is_added(world, &name).await;
        world.players.insert(
            name,
            Played {
                tournament,
                entered: None,
            },
        );
    }
}

/// A player called `name` added to the tournament, held to have been added, and the id it was
/// given.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the player's id
/// in JSON.
async fn a_player_is_added(world: &mut TestControlSite, name: &str) -> String {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": { "name": name },
    });
    controlled(world, PLAYERS, body).await;
    answered_with(world, StatusCode::CREATED);
    told_id(world)
}

// Not asserted, since what the site answers is the scenario's own Then where it is a When, and
// the game is kept to be withdrawn or archived where it was added.
/// Asks the control to add a game Ann won from Bea `winner` to `loser` in the block, and keeps the
/// game where it was added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the game was added without telling its id
/// in JSON.
#[given(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
#[when(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
async fn ann_beat_bea(world: &mut TestControlSite, winner: u32, loser: u32) {
    let body = a_game(world, winner, loser);
    controlled(world, GAMES, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.game = Some(told_id(world));
    }
}

/// Added at the moment `at`, which the site is told, and held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} to {int} in the block at {string} through the control"
)]
async fn ann_beat_bea_at(world: &mut TestControlSite, winner: u32, loser: u32, at: String) {
    let mut body = a_game(world, winner, loser);
    body["at"] = Value::from(at);
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Each side said as the hoops it made of its target, as an Advantage game is, and held to have
/// been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} of {int} to {int} of {int} in the block through the control"
)]
async fn ann_beat_bea_by_advantage(
    world: &mut TestControlSite,
    winner_hoops: u32,
    winner_target: u32,
    loser_hoops: u32,
    loser_target: u32,
) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerHoops": winner_hoops,
        "winnerTarget": winner_target,
        "loser": in_the_block(world, "Bea"),
        "loserHoops": loser_hoops,
        "loserTarget": loser_target,
    });
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// A game Ann won from Bea in the block, each score written as the dialog writes it.
fn a_game(world: &TestControlSite, winner: u32, loser: u32) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerScore": winner.to_string(),
        "loser": in_the_block(world, "Bea"),
        "loserScore": loser.to_string(),
    })
}

/// Between two made-up players, which no block has.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a game between two players who are not in the block is added through the control")]
async fn a_game_between_players_not_in_the_block(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": "11111111-1111-4111-8111-111111111111",
        "winnerScore": "26",
        "loser": "22222222-2222-4222-8222-222222222222",
        "loserScore": "20",
    });
    controlled(world, GAMES, body).await;
}

/// Has the control withdraw the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is withdrawn through the control")]
async fn the_score_is_withdrawn(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_WITHDRAWN, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control archive the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is archived through the control")]
async fn the_score_is_archived(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_ARCHIVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// The game the control added last, named as withdrawing or archiving it names it.
///
/// # Panics
///
/// Where the control added no game.
fn the_game(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "game": world.game.clone().expect("No game was added."),
    })
}

/// Asks the control to withdraw Bea from the block.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("Bea is withdrawn from the block through the control")]
async fn bea_is_withdrawn(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, WITHDRAWN, body).await;
}

/// Has the control move Bea up in the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is moved up in the block through the control")]
async fn bea_is_moved_up_in_the_block(world: &mut TestControlSite) {
    let mut body = bea_in_the_block(world);
    body["direction"] = Value::from("up");
    controlled(world, ENTERED_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control remove Bea from the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is removed from the block through the control")]
async fn bea_is_removed(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, REMOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control give Ann a carry forward of `wins` match wins, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "Ann is given a carry forward of {int} match wins through the control")]
async fn ann_is_given_a_carry_forward(world: &mut TestControlSite, wins: u32) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Ann"),
        "counts": { "matchWins": wins },
    });
    controlled(world, CARRIED_FORWARD, body).await;
    answered_with(world, StatusCode::OK);
}

/// Bea as the block knows her.
fn bea_in_the_block(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Bea"),
    })
}

/// Asks the control to archive the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given("the block is archived through the control")]
#[when("the block is archived through the control")]
async fn the_block_is_archived(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_ARCHIVED, body).await;
}

/// Asks the control to restore the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("the block is restored through the control")]
async fn the_block_is_restored(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_RESTORED, body).await;
}

/// The block the control added last, named as archiving or restoring it names it.
fn the_block_named(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
    })
}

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

/// Asks the control to archive the player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "{string} is archived through the control")]
async fn a_player_is_archived(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
    });
    controlled(world, PLAYERS_ARCHIVED, body).await;
}

/// Asks the control to anonymise the player `name`, as the manager, with a comment.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "{string} is anonymised through the control")]
async fn a_player_is_anonymised(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "players": [{
            "tournament": the_tournament(world),
            "player": in_the_tournament(world, &name),
        }],
        "comment": "Please take my name off the site.",
    });
    controlled(world, PLAYERS_ANONYMISED, body).await;
}

/// Has the control move the player `name` up in the tournament, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is moved up in the tournament through the control")]
async fn a_player_is_moved_up(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "direction": "up",
    });
    controlled(world, PLAYERS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Known by the new name from then on.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is renamed to {string} through the control")]
async fn a_player_is_renamed(world: &mut TestControlSite, name: String, renamed: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "details": { "name": renamed },
    });
    controlled(world, PLAYERS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
    if let Some(played) = world.players.get(&name).cloned() {
        world.players.insert(renamed, played);
    }
}

/// Has the control pair the players `first` and `second`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} and {string} are paired through the control")]
async fn two_players_are_paired(world: &mut TestControlSite, first: String, second: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "first": in_the_tournament(world, &first),
        "second": in_the_tournament(world, &second),
    });
    controlled(world, PAIRS, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to change the world ranking name of the player `name` to `to`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "the world ranking name of {string} is changed to {string} through the control")]
async fn the_world_ranking_name_is_changed(world: &mut TestControlSite, name: String, to: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "name": to,
    });
    controlled(world, WORLD_RANKING_NAMES, body).await;
}

/// Has the control make `address` a manager of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a manager of the tournament through the control")]
async fn made_a_manager(world: &mut TestControlSite, address: String) {
    made_a(world, MANAGERS, &address).await;
}

/// Has the control make `address` a scorer of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a scorer of the tournament through the control")]
async fn made_a_scorer(world: &mut TestControlSite, address: String) {
    made_a(world, SCORERS, &address).await;
}

/// The account for `address` made one of those `path` makes, and held to have been made one.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
async fn made_a(world: &mut TestControlSite, path: &str, address: &str) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "emailAddress": address,
    });
    controlled(world, path, body).await;
    answered_with(world, StatusCode::OK);
}

/// With a round for each halving of its places, each the best of one, and held to have been
/// added.
///
/// # Panics
///
/// Where the knockout is of no places, no site was started, or the control's answer is not
/// `201 Created` telling the knockout's id in JSON.
#[when(expr = "a knockout of {int} places is added through the control")]
#[given(expr = "a knockout of {int} places is added through the control")]
async fn a_knockout_is_added(world: &mut TestControlSite, places: u32) {
    let rounds: Vec<u32> = (0..places.ilog2()).map(|_| 1).collect();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Knockout A",
        "places": places,
        "rounds": rounds,
    });
    controlled(world, KNOCKOUTS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

// The bye is the tournament player no tournament has.
/// Has the control enter a bye in the knockout, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[when("a bye is entered in the knockout through the control")]
async fn a_bye_is_entered(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": "tournament-player/00000000-0000-0000-0000-000000000000",
    });
    controlled(world, ENTERED, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Asks the control to add a Swiss to the tournament.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a Swiss is added through the control")]
async fn a_swiss_is_added(world: &mut TestControlSite) {
    let body =
        json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": "Swiss A" });
    controlled(world, SWISSES, body).await;
}

/// Asks the control to add a losers knockout of the knockout's first round.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a losers knockout of the first round of the knockout is added through the control")]
async fn a_losers_knockout_is_added(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Losers A",
        "from": the_block(world),
        "round": 0,
    });
    controlled(world, LOSERS_KNOCKOUTS, body).await;
}

// Not asserted, since what the page says is the scenario's own Then.
/// Asks for the tournament's own page, at the address the control told.
///
/// # Panics
///
/// As `the_tournaments_page` does: where no tournament was made, or no site was started.
#[when("the tournament's page is asked for")]
async fn the_tournaments_page_is_asked_for(world: &mut TestControlSite) {
    let answer = the_tournaments_page(world).await;
    world.asked = world.address.as_ref().map(|address| format!("/{address}"));
    world.answer = Some(answer);
}

/// Checks that the tournament's page says `words`.
///
/// # Panics
///
/// Where nothing was asked of the site, or the page does not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page says {string}")]
fn the_tournaments_page_says(world: &mut TestControlSite, words: String) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    assert!(page.contains(&words), "The page does not say {words}.");
}

/// Has the control add the note called `title` saying `description`, and keeps it.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the note's id in
/// JSON.
#[given(expr = "a note called {string} saying {string} is added through the control")]
async fn a_note_is_added(world: &mut TestControlSite, title: String, description: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "title": title,
        "description": description,
    });
    controlled(world, NOTES, body).await;
    answered_with(world, StatusCode::CREATED);
    world.note = Some(told_id(world));
}

/// Has the control edit the note to be called `title` saying `description`, and checks that it did.
///
/// # Panics
///
/// Where no note was added, no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the note is edited to be called {string} saying {string} through the control")]
async fn the_note_is_edited(world: &mut TestControlSite, title: String, description: String) {
    let mut body = the_note(world);
    body["title"] = Value::from(title);
    body["description"] = Value::from(description);
    controlled(world, NOTES_EDITED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to delete the note it added.
///
/// # Panics
///
/// Where no note was added, or no site was started.
#[when("the note is deleted through the control")]
async fn the_note_is_deleted(world: &mut TestControlSite) {
    let body = the_note(world);
    controlled(world, NOTES_DELETED, body).await;
}

/// The note the control added, named as editing or deleting it names it.
///
/// # Panics
///
/// Where the control added no note.
fn the_note(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "note": world.note.clone().expect("No note was added."),
    })
}

/// Asks the control what the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("what the tournament holds is asked for")]
async fn what_the_tournament_holds_is_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(TOURNAMENTS_KEPT, "id", &id)).await;
}

/// The first block among what the tournament was told to hold.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not JSON or tells of no block with an id, or,
/// as `asked_of_the_control` does, where the site was given no token or the control's answer is not
/// `200 OK`.
#[when("the games of the block are asked for")]
async fn the_games_of_the_block_are_asked_for(world: &mut TestControlSite) {
    let held = read_whole(world);
    let block = held["competitions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|each| each["kind"] == "block")
        .expect("The tournament holds no block.");
    let id = block["id"].as_str().expect("an id told").to_owned();
    asked_of_the_control(world, with_the_field(COMPETITIONS_KEPT, "id", &id)).await;
}

/// Asks the control for the notes the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("the notes the tournament holds are asked for")]
async fn the_notes_are_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(NOTES_KEPT, "id", &id)).await;
}

/// Checks that the control told of the block `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string}")]
fn it_is_told_to_hold_the_block(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions
            .iter()
            .any(|each| each["name"] == name.as_str() && each["kind"] == "block"),
        "{held}"
    );
}

/// Checks that the control told of the block `name`, played as Advantage.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name` played as Advantage.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string} played as Advantage")]
fn it_is_told_to_hold_the_block_played_as_advantage(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions.iter().any(|each| each["name"] == name.as_str()
            && each["kind"] == "block"
            && each["rules"]["advantage"] == true),
        "{held}"
    );
}

/// Checks that the control told of the player `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no player called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the player {string}")]
fn it_is_told_to_hold_the_player(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players.iter().any(|each| each["name"] == name.as_str()),
        "{held}"
    );
}

/// Checks that the control told that what it told of is not archived.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// does not tell that it is not archived.
#[then("it is told not to be archived")]
fn it_is_told_not_to_be_archived(world: &mut TestControlSite) {
    let held = read_whole(world);
    assert_eq!(held["archived"], false, "{held}");
}

/// Checks that the control told of a game written `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold a game written {string} to {string}")]
fn it_is_told_to_hold_a_game_written(world: &mut TestControlSite, winner: String, loser: String) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerWritten"] == winner.as_str()
                && game["loserWritten"] == loser.as_str()),
        "{held}"
    );
}

/// Checks that the control told of a game won `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[then(expr = "it is told to hold a game won {int} to {int}")]
fn it_is_told_to_hold_a_game_won(world: &mut TestControlSite, winner: u64, loser: u64) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerScore"] == winner && game["loserScore"] == loser),
        "{held}"
    );
}

/// Checks that the control told of `count` players.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of more or fewer players than `count`.
#[then(regex = r"^it is told to hold (\d+) players?$")]
fn it_is_told_to_hold_players(world: &mut TestControlSite, count: usize) {
    let held = read_whole(world);
    let players = held["players"].as_array().map_or(0, Vec::len);
    assert_eq!(players, count, "{held}");
}

/// Checks that the control told of a player who carries forward `wins` match wins.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such player.
#[then(expr = "it is told that a player carries forward {int} match wins")]
fn a_player_carries_forward(world: &mut TestControlSite, wins: u64) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players
            .iter()
            .any(|player| player["carryForward"]["matchWins"] == wins),
        "{held}"
    );
}

/// Checks that the control told of the note called `title` saying `description`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such note.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the note {string} saying {string}")]
fn it_is_told_to_hold_the_note(world: &mut TestControlSite, title: String, description: String) {
    let held = read_whole(world);
    let notes = held.as_array().cloned().unwrap_or_default();
    assert!(
        notes
            .iter()
            .any(|note| note["title"] == title.as_str()
                && note["description"] == description.as_str()),
        "{held}"
    );
}
