//! What the admin's scenarios say is already there, in `support/already_there/admin_steps.rs`: a
//! tournament that is there, and its players.

use super::super::super::running::control::{AccountToMake, accounts_for, make_account};
use super::super::super::running::kept::kept_of;
use super::super::super::world::WebWorld;
use super::super::tournaments::create_tournament;
use cucumber::given;
use serde_json::{Map, Value, json};
use std::sync::atomic::{AtomicU32, Ordering};

use super::{player_of, surely, told, tournament_for};

#[given(
    expr = "{string} has created the tournament {string} starting at {string} in the sport {string}"
)]
async fn has_created_the_tournament_starting_at_in_the_sport(
    world: &mut WebWorld,
    manager: String,
    name: String,
    starts: String,
    sport: String,
) {
    let Value::Object(changes) = json!({ "starts": starts, "finishes": starts, "sport": sport })
    else {
        unreachable!("the changes written as an object")
    };
    create_tournament(world, &manager, &name, None, &changes).await;
}

// A manager or a scorer of a tournament, each told to the control at its own path.
async fn has_made(world: &WebWorld, role: &str, manager: &str, made: &str, tournament: &str) {
    told(
        &format!("make {made} a {role}"),
        &format!("/tournaments/{role}s"),
        json!({
            "manager": manager,
            "tournament": tournament_for(world, tournament).id,
            "emailAddress": made,
        }),
    )
    .await;
}

#[given(expr = "{string} has made {string} a manager of {string}")]
async fn has_made_a_manager_of(
    world: &mut WebWorld,
    manager: String,
    made: String,
    tournament: String,
) {
    has_made(world, "manager", &manager, &made, &tournament).await;
}

#[given(expr = "{string} has made {string} a scorer of {string}")]
async fn has_made_a_scorer_of(
    world: &mut WebWorld,
    manager: String,
    made: String,
    tournament: String,
) {
    has_made(world, "scorer", &manager, &made, &tournament).await;
}

#[given(expr = "{string} has renamed the player {string} in {string} to {string}")]
async fn has_renamed_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    renamed: String,
) {
    let kept = kept_of(world, &tournament).await;
    let found = kept
        .players
        .iter()
        .find(|each| each.name == player)
        .unwrap_or_else(|| panic!("{tournament} has no player {player}."));
    // Said again as they are but for the name, since an update says everything.
    told(
        "rename the player",
        "/tournaments/players/update",
        json!({
            "manager": manager,
            "tournament": tournament_for(world, &tournament).id,
            "player": found.id,
            "details": {
                "name": renamed,
                "representing": found.representing,
                "flag": found.flag,
            },
        }),
    )
    .await;
}

#[given(regex = r#"^"([^"]*)" has moved the player "([^"]*)" in "([^"]*)" (up|down)$"#)]
async fn has_moved_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    direction: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the player",
        "/tournaments/players/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "player": surely(player_of(&kept, &tournament, &player)),
            "direction": direction,
        }),
    )
    .await;
}

#[given(expr = "{string} has paired the players {string} and {string} in {string}")]
async fn has_paired_the_players(
    world: &mut WebWorld,
    manager: String,
    first: String,
    second: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "pair the players",
        "/tournaments/pairs",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "first": surely(player_of(&kept, &tournament, &first)),
            "second": surely(player_of(&kept, &tournament, &second)),
        }),
    )
    .await;
}

// A player of the tournament who represents a club, whatever else they are called. Counted over
// the whole run, so that no two are called the same.
static REPRESENTED: AtomicU32 = AtomicU32::new(0);

#[given(expr = "a player of {string} represents {string}")]
async fn a_player_of_represents(world: &mut WebWorld, tournament: String, representing: String) {
    let represented = REPRESENTED.fetch_add(1, Ordering::SeqCst) + 1;
    // A tournament of somebody else's, which the scenario need say no more of.
    if !world.tournaments.contains_key(&tournament) {
        let organiser = "organiser@example.com";
        if accounts_for(organiser).await == 0 {
            make_account(&AccountToMake {
                email_address: organiser.to_owned(),
                ..AccountToMake::default()
            })
            .await;
        }
        create_tournament(world, organiser, &tournament, None, &Map::new()).await;
    }
    let made = tournament_for(world, &tournament);
    told(
        "add the player",
        "/tournaments/players",
        json!({
            "manager": made.manager,
            "tournament": made.id,
            "player": { "name": format!("Member {represented}"), "representing": representing },
        }),
    )
    .await;
}

#[given(expr = "the player is to have the world ranking name {string}")]
async fn the_player_is_to_have_the_world_ranking_name(world: &mut WebWorld, name: String) {
    world
        .of_the_next_player
        .insert("worldRankingName".to_owned(), json!(name));
}
