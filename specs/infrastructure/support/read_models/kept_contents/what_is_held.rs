//! The world and steps of what a tournament holds, in `support/read_models/kept_contents.rs`: what
//! is held.

use crate::held_tournaments::HeldTournaments;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{then, when};
use serde_json::{Value, json};
use std::str::FromStr;

/// A player as the table of tournament players keeps them, in the order `read_back_of` asks for.
pub(super) type PlayerRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    bool,
    Option<String>,
    Option<String>,
    i64,
    Option<i64>,
    Option<String>,
);

/// Reads back the players the tournament `tournament` holds.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the database cannot be reached or does
/// not answer, as `read_back_of` says.
#[when(expr = "the players of {string} are read back")]
async fn read_back(world: &mut HeldTournaments, tournament: String) {
    let (_, id, _) = world
        .made
        .iter()
        .find(|(each, _, _)| *each == tournament)
        .unwrap_or_else(|| panic!("No tournament called {tournament} was created."));
    let id = id.value().to_owned();
    read_back_of(world, id).await;
}

/// Reads back the players held of the stream that is not a tournament's.
///
/// # Panics
///
/// Where no other stream was written to, or the database cannot be reached or does not answer, as
/// `read_back_of` says.
#[when(expr = "the players of that stream are read back")]
async fn read_back_that_stream(world: &mut HeldTournaments) {
    let stream = world
        .other_stream
        .clone()
        .expect("No other stream was written to.");
    read_back_of(world, stream).await;
}

/// Reads back the players the tournament `id` holds.
///
/// # Panics
///
/// Where the database cannot be reached, or does not answer what is asked.
async fn read_back_of(world: &mut HeldTournaments, id: String) {
    let standing = world.standing().await;
    let rows: Vec<PlayerRow> = sqlx::query_as(
        "select name, world_ranking_name, handicap::text, representing, flag, slug, archived,
                ac_world_ranking_id, gc_world_ranking_id,
                round(extract(epoch from changed_at) * 1000)::bigint, position::bigint,
                world_ranking_player_id
           from tournament_players
          where tournament_id = $1",
    )
    .bind(id)
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
    world.players_held = rows
        .into_iter()
        .map(
            |(
                name,
                ranked,
                handicap,
                representing,
                flag,
                slug,
                archived,
                ac,
                gc,
                changed,
                order,
                tied,
            )| {
                json!({
                    "name": name,
                    "worldRankingName": ranked,
                    "handicap": handicap,
                    "representing": representing,
                    "flag": flag,
                    "slug": slug,
                    "archived": archived,
                    "ac": ac,
                    "gc": gc,
                    "changedAt": changed,
                    "order": order,
                    "tiedTo": tied,
                })
            },
        )
        .collect();
}

/// Checks `count` players were read back.
///
/// # Panics
///
/// Where any other number of players was read back.
#[then(regex = r"^(\d+) players? (?:is|are) held$")]
pub(super) fn players_held(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.players_held.len(), count, "{:?}", world.players_held);
}

/// Checks the player `name` is among those read back.
///
/// # Panics
///
/// Where no player called `name` is among those read back.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held")]
fn is_held(world: &mut HeldTournaments, name: String) {
    world.held_player(&name);
}

/// Checks the player `name` is held with the order `order`, as the tournament keeps it.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held with another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held with the order {int}")]
fn held_with_the_order(world: &mut HeldTournaments, name: String, order: i64) {
    assert_eq!(world.held_player(&name)["order"], json!(order));
}

/// Checks the player `name` is held with the world ranking name `ranked`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held with another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held with the world ranking name {string}")]
fn held_with_the_world_ranking_name(world: &mut HeldTournaments, name: String, ranked: String) {
    assert_eq!(world.held_player(&name)["worldRankingName"], ranked);
}

// As the number it is, written as the database writes it back: with no fraction where it is whole.
/// Checks the player `name` is held with the handicap `handicap`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held with another
/// handicap, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held with the handicap {string}")]
fn held_with_the_handicap(world: &mut HeldTournaments, name: String, handicap: String) {
    let held = world.held_player(&name)["handicap"]
        .as_str()
        .map(|written| written.trim_end_matches(".0").to_owned());
    assert_eq!(held, Some(handicap));
}

/// Checks the player `name` is held with no handicap.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held with one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held with no handicap")]
fn held_with_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["handicap"], Value::Null);
}

/// Checks the player `name` is held representing `representing`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held representing
/// anything else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held representing {string}")]
fn held_representing(world: &mut HeldTournaments, name: String, representing: String) {
    assert_eq!(world.held_player(&name)["representing"], representing);
}

/// Checks the player `name` is held representing nothing.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held representing
/// something.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held representing nothing")]
fn held_representing_nothing(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["representing"], Value::Null);
}

/// Checks the player `name` is held flying the flag `flag`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held flying another,
/// or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held flying the flag {string}")]
fn held_flying_the_flag(world: &mut HeldTournaments, name: String, flag: String) {
    assert_eq!(world.held_player(&name)["flag"], flag);
}

/// Checks the player `name` is held with the slug `slug`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held with another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held with the slug {string}")]
fn held_with_the_slug(world: &mut HeldTournaments, name: String, slug: String) {
    assert_eq!(world.held_player(&name)["slug"], slug);
}

/// Checks the player `name` is held as archived.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are not held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as archived")]
fn held_as_archived(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["archived"], true);
}

/// Checks the player `name` is held as not archived.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as not archived")]
fn held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["archived"], false);
}

/// Checks the player `name` is held as last changed at `at`.
///
/// # Panics
///
/// Where `at` is not a moment, where no player called `name` is among those read back, or where
/// they are held as last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as last changed at {string}")]
fn held_as_last_changed_at(world: &mut HeldTournaments, name: String, at: String) {
    let at = ReadOnlyDate::from_str(&at).expect("a moment").to_millis();
    assert_eq!(world.held_player(&name)["changedAt"], at);
}

/// Checks the player `name` is held as last changed no later than now.
///
/// # Panics
///
/// Where no player called `name` is among those read back, where they are held with no moment they
/// were changed, where the machine's clock cannot be read, as `now_in_milliseconds` says, or where
/// they were changed later than now.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as last changed no later than now")]
fn held_as_last_changed_by_now(world: &mut HeldTournaments, name: String) {
    let held = world.held_player(&name)["changedAt"]
        .as_i64()
        .expect("a moment");
    assert!(held <= now_in_milliseconds(), "{held} is later than now.");
}

/// Now, in milliseconds, as the machine's clock says.
///
/// # Panics
///
/// Where the machine's clock is set before 1970, or so far after it that its milliseconds cannot be
/// counted.
fn now_in_milliseconds() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after 1970")
            .as_millis(),
    )
    .expect("a moment")
}

/// Checks the player `name` is held as player `number` of the association croquet rankings.
///
/// # Panics
///
/// Where the rankings keep no player `number`, as `HeldTournaments::ranked_id` says; where no
/// player called `name` is among those read back; or where they are held as another player, or
/// none.
#[then(expr = "the player {string} is held as association croquet player {int}")]
async fn held_as_association_croquet(world: &mut HeldTournaments, name: String, number: i32) {
    let id = world
        .ranked_id("ac_world_ranking_players", "ac_world_ranking_id", number)
        .await;
    assert_eq!(world.held_player(&name)["ac"], json!(id));
}

/// Checks the player `name` is held as player `number` of the golf croquet rankings.
///
/// # Panics
///
/// Where the rankings keep no player `number`, as `HeldTournaments::ranked_id` says; where no
/// player called `name` is among those read back; or where they are held as another player, or
/// none.
#[then(expr = "the player {string} is held as golf croquet player {int}")]
async fn held_as_golf_croquet(world: &mut HeldTournaments, name: String, number: i32) {
    let id = world
        .ranked_id("gc_world_ranking_players", "gc_world_ranking_id", number)
        .await;
    assert_eq!(world.held_player(&name)["gc"], json!(id));
}

/// Checks the player `name` is held as no player of the association croquet rankings.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held as one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as no association croquet player")]
fn held_as_no_association_croquet_player(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["ac"], Value::Null);
}

/// Checks the player `name` is held tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held tied to another
/// or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held tied to the world ranking player whose id is {string}")]
fn held_tied_to(world: &mut HeldTournaments, name: String, id: String) {
    assert_eq!(world.held_player(&name)["tiedTo"], json!(id));
}

/// Checks the player `name` is held tied to no world ranking player.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held tied to no world ranking player")]
fn held_tied_to_nobody(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["tiedTo"], Value::Null);
}

/// Checks the player the scenario called `called`, anonymised and so called by their id, is held
/// tied to no world ranking player.
///
/// # Panics
///
/// Where no player called `called` was added, they are not held by their anonymous name, or they
/// are held tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player who was {string} is held tied to no world ranking player")]
fn anonymised_held_tied_to_nobody(world: &mut HeldTournaments, called: String) {
    let (_, _, now) = world.the_player_made(&called);
    let id = TournamentPlayerId::from_str(now["playerId"].as_str().expect("an id"))
        .expect("a player id");
    let name = anonymised_name_of(id.uuid());
    assert_eq!(world.held_player(&name)["tiedTo"], Value::Null);
}

/// Checks the player `name` is held as no player of the golf croquet rankings.
///
/// # Panics
///
/// Where no player called `name` is among those read back, or where they are held as one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held as no golf croquet player")]
fn held_as_no_golf_croquet_player(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_player(&name)["gc"], Value::Null);
}
