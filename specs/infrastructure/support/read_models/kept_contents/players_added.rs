//! The world and steps of what a tournament holds, in `support/read_models/kept_contents.rs`:
//! players added and changed.

use crate::held_tournaments::HeldTournaments;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, when};
use serde_json::json;
use std::str::FromStr;

use super::{AT, MANAGER};

/// Found at the slug their name makes, as the tournament gives one to a player it adds.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is added to {string}")]
async fn is_added(world: &mut HeldTournaments, called: String, tournament: String) {
    let mut player = world.player_to_be(&called).clone();
    player["playerId"] = json!(TournamentPlayerId::mint().value());
    let mut said = player.clone();
    said["createdBy"] = json!(MANAGER);
    said["occurredAt"] = json!(AT);
    said["slug"] = json!(called.to_lowercase().replace(' ', "-"));
    said["order"] = json!(world.next_player_order(&tournament));
    world
        .players_made
        .push((called, tournament.clone(), player));
    world
        .append_to(&tournament, "tournament-player-added", &said)
        .await;
}

/// Renames the player `called` to `renamed`, at the moment every change is made.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is renamed {string}")]
async fn is_renamed(world: &mut HeldTournaments, called: String, renamed: String) {
    is_renamed_at(world, called, renamed, AT.to_owned()).await;
}

/// Renames the player `called` to `renamed` at `at`, calling them by their new name from here on.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is renamed {string} at {string}")]
async fn is_renamed_at(world: &mut HeldTournaments, called: String, renamed: String, at: String) {
    world
        .player_updated(&called, &at, |now| now["name"] = json!(renamed))
        .await;
    // Called by their new name from here on.
    world.the_player_made(&called).0 = renamed;
}

/// Gives the player `called` the world ranking name `ranked`.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is given the world ranking name {string}")]
async fn is_given_the_world_ranking_name(
    world: &mut HeldTournaments,
    called: String,
    ranked: String,
) {
    world
        .player_updated(&called, AT, |now| now["worldRankingName"] = json!(ranked))
        .await;
}

/// Updates the player `called` to be tied to nobody, and to be as they were otherwise.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is updated to be tied to no world ranking player")]
async fn is_untied(world: &mut HeldTournaments, called: String) {
    world
        .player_updated(&called, AT, |now| {
            if let Some(now) = now.as_object_mut() {
                now.remove("worldRankingPlayerId");
            }
        })
        .await;
}

/// Keeps the player `called` as anonymised.
///
/// # Panics
///
/// Where no player called `called` was added, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is anonymised")]
async fn is_anonymised(world: &mut HeldTournaments, called: String) {
    world
        .player_event(&called, "tournament-player-anonymised", AT, &json!({}))
        .await;
}

/// Gives the player `called` the handicap `handicap`.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is given the handicap {string}")]
async fn is_given_the_handicap(world: &mut HeldTournaments, called: String, handicap: String) {
    world
        .player_updated(&called, AT, |now| now["handicap"] = json!(handicap))
        .await;
}

/// Makes the player `called` represent `representing`.
///
/// # Panics
///
/// Where no player called `called` was added, or the update cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is made to represent {string}")]
async fn is_made_to_represent(world: &mut HeldTournaments, called: String, representing: String) {
    world
        .player_updated(&called, AT, |now| now["representing"] = json!(representing))
        .await;
}

/// Archives the player `called`, at the moment every change is made.
///
/// # Panics
///
/// Where no player called `called` was added, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is archived")]
async fn is_archived(world: &mut HeldTournaments, called: String) {
    is_archived_at(world, called, AT.to_owned()).await;
}

/// Archives the player `called` at `at`.
///
/// # Panics
///
/// Where no player called `called` was added, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is archived at {string}")]
async fn is_archived_at(world: &mut HeldTournaments, called: String, at: String) {
    let tournament = world.the_player_made(&called).1.clone();
    let order = json!({ "order": world.next_player_order(&tournament) });
    world
        .player_event(&called, "tournament-player-archived", &at, &order)
        .await;
}

/// Restores the player `called`, at the moment every change is made.
///
/// # Panics
///
/// Where no player called `called` was added, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is restored")]
async fn is_restored(world: &mut HeldTournaments, called: String) {
    is_restored_at(world, called, AT.to_owned()).await;
}

/// Restores the player `called` at `at`.
///
/// # Panics
///
/// Where no player called `called` was added, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the player {string} is restored at {string}")]
async fn is_restored_at(world: &mut HeldTournaments, called: String, at: String) {
    world
        .player_event(&called, "tournament-player-restored", &at, &json!({}))
        .await;
}

/// Moves the player `called` up a place, as the tournament moves one, so that the order they are
/// given, and any spacing out it takes first, is the tournament's.
///
/// # Panics
///
/// Where no player called `called` was added, their id cannot be read, or the tournament refuses
/// the move or its events cannot be projected, as `HeldTournaments::done_to` says.
#[given(expr = "the player {string} is moved up")]
async fn is_moved_up(world: &mut HeldTournaments, called: String) {
    let (_, tournament, player) = world.the_player_made(&called).clone();
    let id = TournamentPlayerId::from_str(player["playerId"].as_str().expect("an id"))
        .expect("a player's id");
    world
        .done_to(&tournament, |each, by, at| {
            each.move_player(&id, Direction::Up, by, at)
        })
        .await;
}

// The tournament spaces its players out only on the way to moving one where there is no room left,
// which takes a dozen moves to come to; the event it records is written here as it would be.
/// Spaces the players of `tournament` out again, naming every one of them, archived or not, lowest
/// order first, as the tournament would.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the event cannot be appended, as
/// `HeldTournaments::append_to` says.
#[given(expr = "the players of {string} are spaced out")]
async fn are_spaced_out(world: &mut HeldTournaments, tournament: String) {
    let held = world.the_tournament(&tournament);
    let mut players = held.players();
    players.sort_by_key(|player| player.order());
    let ids: Vec<String> = players
        .iter()
        .map(|player| player.id().value().to_owned())
        .collect();
    let said = json!({
        "createdBy": MANAGER,
        "occurredAt": AT,
        "playerIds": ids,
    });
    world
        .append_to(&tournament, "tournament-players-spaced-out", &said)
        .await;
}

/// A player's event in the stream of something other than a tournament, as a stream of the wrong
/// kind handed over by a fault would be. The stream is what is read back after.
///
/// # Panics
///
/// Where the event cannot be read from what it says, which is a fault in the step, or it cannot be
/// projected, as `HeldTournaments::project` says. Otherwise never in practice: only where
/// `Event::from_stored` does, and it says why it does not.
#[given(expr = "a player is added in a stream that is not a tournament's")]
async fn added_elsewhere(world: &mut HeldTournaments) {
    let stream = format!("competition/{}", uuid::Uuid::new_v4());
    let said = json!({
        "createdBy": MANAGER,
        "occurredAt": AT,
        "playerId": TournamentPlayerId::mint().value(),
        "name": "Sam Someone",
        "slug": "sam-someone",
        "order": 1,
    });
    let event = croquetscores_domain::events::Event::from_stored("tournament-player-added", &said)
        .expect("an event");
    world.project(stream.clone(), 1, vec![event]).await;
    world.other_stream = Some(stream);
}

/// Written straight into the table, as a row a fault left there would be.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the scenario's database cannot be made
/// or reached, or does not take the row.
#[given(expr = "a player is kept of {string} that no event says")]
async fn a_player_no_event_says(world: &mut HeldTournaments, tournament: String) {
    let id = world
        .made
        .iter()
        .find(|(each, _, _)| *each == tournament)
        .map(|(_, id, _)| id.value().to_owned())
        .expect("made");
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournament_players (player_id, tournament_id, name, world_ranking_name)
         values ($1, $2, 'Nobody Said', 'Nobody Said')",
    )
    .bind(TournamentPlayerId::mint().value())
    .bind(id)
    .execute(&standing.database.pool())
    .await
    .expect("kept");
}

// As the table was before it kept an order, which no event of the scenario's can make: the
// scenario's database was made from every migration, so the column is taken away again. The table
// is the whole read model's, so every tournament held loses its players' order with the first. The
// scenario's events are projected without being kept, so the tournament's are kept here, as the
// event store would have kept them, for the migration to read.
/// Takes away the order kept of the players of `tournament`, as it was before one was kept, and
/// keeps the tournament's events in the events table.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the scenario's database cannot be made
/// or reached, or does not take the change or the events.
#[given(expr = "the players of {string} were kept before their order was")]
async fn kept_before_their_order(world: &mut HeldTournaments, tournament: String) {
    let (_, id, events) = world
        .made
        .iter()
        .find(|(each, _, _)| *each == tournament)
        .cloned()
        .unwrap_or_else(|| panic!("No tournament called {tournament} was created."));
    let standing = world.standing().await;
    let pool = standing.database.pool();
    for (version, event) in (1..).zip(&events) {
        sqlx::query("insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)")
            .bind(id.value())
            .bind(version)
            .bind(event.name())
            .bind(event.data())
            .execute(&pool)
            .await
            .expect("kept");
    }
    sqlx::query("alter table tournament_players drop column if exists position")
        .execute(&pool)
        .await
        .expect("taken away");
}

/// Applies the migration that keeps the players' order, alone, to the scenario's database. It is
/// found by the end of its name, so that it is still found when it is numbered again to follow a
/// migration that landed first.
///
/// # Panics
///
/// Where the migration cannot be found or read, or the database cannot be reached or does not take
/// it.
#[when("the database is migrated to keep the players' order")]
async fn migrated_to_keep_the_order(world: &mut HeldTournaments) {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/crates/infrastructure/migrations");
    let file = std::fs::read_dir(&directory)
        .expect("the migrations")
        .map(|entry| entry.expect("a migration").path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with("-tournament-players-position.sql"))
        })
        .expect("the migration that keeps the players' order");
    let sql = std::fs::read_to_string(&file).expect("the migration");
    let standing = world.standing().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&standing.database.pool())
        .await
        .expect("applied");
}
