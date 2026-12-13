//! The steps of `test_control.feature` that give the site the players the world rankings hold, and
//! what the control tells of them.

use cucumber::{given, then, when};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use crate::{
    TestControlSite, WORLD_RANKING_COUNTRIES, WORLD_RANKING_PLAYERS,
    WORLD_RANKING_PLAYERS_ARCHIVED, WORLD_RANKING_PLAYERS_RENUMBERED, asked_of_the_control,
    controlled, read_whole, told_id, with_the_field,
};

/// A world ranking player given as `body` says, of the sport it names. Not asserted, as the
/// TypeScript steps do not assert it, since whether it was given is the scenario's own Then where
/// it is a When.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
async fn a_world_ranking_player(world: &mut TestControlSite, body: Value) {
    controlled(world, WORLD_RANKING_PLAYERS, body).await;
}

/// Asks the control to give the golf croquet world ranking player `name`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(expr = "the golf croquet world ranking player {string} is given through the control")]
#[when(expr = "the golf croquet world ranking player {string} is given through the control")]
async fn a_golf_croquet_player_is_given(world: &mut TestControlSite, name: String) {
    a_world_ranking_player(world, json!({ "sport": "gc", "name": name })).await;
}

/// Asks the control to give the golf croquet world ranking player `name` with the world ranking
/// number `number`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the golf croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
#[when(
    expr = "the golf croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
async fn a_golf_croquet_player_is_given_with_a_number(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "gc", "name": name, "worldRankingId": number });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the golf croquet world ranking player `name` from `country`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the golf croquet world ranking player {string} from {string} is given through the control"
)]
async fn a_golf_croquet_player_is_given_from(
    world: &mut TestControlSite,
    name: String,
    country: String,
) {
    let body = json!({ "sport": "gc", "name": name, "country": country });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` with the world
/// ranking number `number`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
#[when(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
async fn an_association_croquet_player_is_given(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "ac", "name": name, "worldRankingId": number });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` with the world
/// ranking number `number` from `country`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} from {string} is given through the control"
)]
async fn an_association_croquet_player_is_given_from(
    world: &mut TestControlSite,
    name: String,
    number: i64,
    country: String,
) {
    let body = json!({
        "sport": "ac",
        "name": name,
        "worldRankingId": number,
        "country": country,
    });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to archive the golf croquet world ranking player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given(expr = "the golf croquet world ranking player {string} is archived through the control")]
#[when(expr = "the golf croquet world ranking player {string} is archived through the control")]
async fn a_golf_croquet_player_is_archived(world: &mut TestControlSite, name: String) {
    let body = json!({ "sport": "gc", "name": name });
    controlled(world, WORLD_RANKING_PLAYERS_ARCHIVED, body).await;
}

// Association croquet's, which the control takes a call that names no sport to mean, as the
// TypeScript step calls it.
/// Asks the control to archive the association croquet world ranking player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} is archived through the control"
)]
#[when(
    expr = "the association croquet world ranking player {string} is archived through the control"
)]
async fn an_association_croquet_player_is_archived(world: &mut TestControlSite, name: String) {
    controlled(
        world,
        WORLD_RANKING_PLAYERS_ARCHIVED,
        json!({ "name": name }),
    )
    .await;
}

/// Asks the control to give the golf croquet world ranking player `name` the world ranking number
/// `number`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the golf croquet world ranking player {string} is given the world ranking number {int} through the control"
)]
async fn a_golf_croquet_player_is_renumbered(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "gc", "name": name, "worldRankingId": number });
    controlled(world, WORLD_RANKING_PLAYERS_RENUMBERED, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` the world ranking
/// number `number`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the association croquet world ranking player {string} is given the world ranking number {int} through the control"
)]
async fn an_association_croquet_player_is_renumbered(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "name": name, "worldRankingId": number });
    controlled(world, WORLD_RANKING_PLAYERS_RENUMBERED, body).await;
}

/// Asks the control for the golf croquet world ranking players.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[given("the golf croquet world ranking players are asked for")]
#[when("the golf croquet world ranking players are asked for")]
async fn the_golf_croquet_players_are_asked_for(world: &mut TestControlSite) {
    let path = with_the_field(WORLD_RANKING_PLAYERS, "sport", "gc");
    asked_of_the_control(world, path).await;
}

/// Asks the control for the association croquet world ranking players.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[given("the association croquet world ranking players are asked for")]
#[when("the association croquet world ranking players are asked for")]
async fn the_association_croquet_players_are_asked_for(world: &mut TestControlSite) {
    let path = with_the_field(WORLD_RANKING_PLAYERS, "sport", "ac");
    asked_of_the_control(world, path).await;
}

/// Checks that the control told the players `names`, in that order.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where
/// the names it tells are not `names`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the players told are {string}")]
fn the_players_told_are(world: &mut TestControlSite, names: String) {
    let held = read_whole(world);
    let expected: Vec<&str> = names.split(", ").collect();
    let names: Vec<&str> = held["names"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(names, expected, "{held}");
}

/// The player called `name` among those the control told.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not JSON, or it tells of no player called
/// `name`.
fn player_told(world: &TestControlSite, name: &str) -> Value {
    let held = read_whole(world);
    held["players"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|each| each["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("{name} was not told: {held}"))
}

// Only that it is one of the site's own, since which one is not the control's to say.
/// Checks that the control told an association croquet world ranking id the site gave.
///
/// # Panics
///
/// As `told_id` does: where nothing was asked of the site or its answer tells no id in JSON; or
/// where the id is not one of the site's association croquet world ranking ids.
#[then("the site tells the id it gave the player")]
fn the_site_tells_the_id(world: &mut TestControlSite) {
    let id = told_id(world);
    assert!(
        id.starts_with("ac-world-ranking-id/") && id.len() > 20,
        "{id}"
    );
}

/// Checks that the control told a golf croquet world ranking id the site gave.
///
/// # Panics
///
/// As `told_id` does: where nothing was asked of the site or its answer tells no id in JSON; or
/// where the id is not one of the site's golf croquet world ranking ids.
#[then("the site tells the golf croquet id it gave the player")]
fn the_site_tells_the_golf_croquet_id(world: &mut TestControlSite) {
    let id = told_id(world);
    assert!(
        id.starts_with("gc-world-ranking-id/") && id.len() > 20,
        "{id}"
    );
}

/// Checks that the control told `country` as the country of the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told
/// another country.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country told for {string} is {string}")]
fn the_country_told(world: &mut TestControlSite, name: String, country: String) {
    let player = player_told(world, &name);
    assert_eq!(player["country"], country.as_str(), "{player}");
}

/// Checks that the control told `number` as the world ranking number of the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told
/// another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking number told for {string} is {int}")]
fn the_number_told(world: &mut TestControlSite, name: String, number: i64) {
    let player = player_told(world, &name);
    assert_eq!(player["worldRankingId"], number, "{player}");
}

/// Checks that the control told no moment the player `name` was archived.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told a
/// moment it was archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} was archived is nothing")]
fn archived_at_nothing(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    assert!(player["archivedAt"].is_null(), "{player}");
}

/// Checks that the control told the player `name` changed at `moment`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or, as
/// `within_seconds` does, where a moment in the feature cannot be read, or the control told no
/// moment it changed, or one five seconds or more from `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} changed is {string}")]
fn the_moment_changed(world: &mut TestControlSite, name: String, moment: String) {
    let player = player_told(world, &name);
    within_seconds(&player["changedAt"], &moment);
}

/// Checks that the control told the player `name` was archived at `moment`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or, as
/// `within_seconds` does, where a moment in the feature cannot be read, or the control told no
/// moment it was archived, or one five seconds or more from `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} was archived is {string}")]
fn the_moment_archived(world: &mut TestControlSite, name: String, moment: String) {
    let player = player_told(world, &name);
    within_seconds(&player["archivedAt"], &moment);
}

// Not to the millisecond, since the clock a scenario sets goes on from there, as a clock does, and
// a call is made a few milliseconds after it was set, as the TypeScript step allows.
/// Checks that the moment `told` is within five seconds of `moment`.
///
/// # Panics
///
/// Where a moment in the feature cannot be read, `told` is not a moment, or the two are five
/// seconds or more apart.
fn within_seconds(told: &Value, moment: &str) {
    let told = told.as_str().expect("No moment was told.");
    let (was, expected) = (
        told.parse::<Timestamp>().expect("a moment told"),
        moment.parse::<Timestamp>().expect("a moment expected"),
    );
    assert!(
        was.duration_since(expected).abs() < SignedDuration::from_secs(5),
        "Told {told}, expected near {moment}."
    );
}

/// Keeps the id the control told for the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told no id
/// for that player.
#[given(expr = "the id told for {string} is kept")]
fn the_id_told_is_kept(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    let id = player["id"].as_str().expect("an id told").to_owned();
    world.ids_kept.insert(name, id);
}

/// Checks that the id the control told for the player `name` is the one kept.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where the id it
/// told is not the one kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the id told for {string} is the one kept")]
fn the_id_told_is_the_one_kept(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    assert_eq!(
        player["id"].as_str(),
        world.ids_kept.get(&name).map(String::as_str),
        "{player}"
    );
}

/// Asks the control to have the golf croquet world rankings list name the country `country`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the Golf Croquet world rankings list is said to name the country {string} through the control"
)]
async fn the_list_names_the_country(world: &mut TestControlSite, country: String) {
    let body = json!({ "sport": "gc", "country": country });
    controlled(world, WORLD_RANKING_COUNTRIES, body).await;
}
