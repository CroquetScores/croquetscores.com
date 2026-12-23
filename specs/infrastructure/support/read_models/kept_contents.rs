//! The steps of what is in a tournament, over the world of the tournaments the read models hold, in
//! `support/read_models/held_tournaments.rs`: players added to and changed in its tournaments, by
//! events made as the tournament would make them; the world rankings' players, written into their
//! tables as their lists keep them; and the players' table read back. Included by the steps of
//! `read_models/tournament_contents.feature`.
use std::str::FromStr;

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use croquetscores_domain::tournaments::orders::{Direction, ORDER_STEP};
use croquetscores_domain::tournaments::tournament::RenameToFollow;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::held_tournaments::HeldTournaments;

/// Whoever manages, where nothing turns on it.
const MANAGER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

/// Every change is made at the same moment, unless a scenario says when.
const AT: &str = "2026-09-26T10:00:00.000Z";

impl HeldTournaments {
    /// What the player the scenario calls `called` is to be when added, made where it said nothing
    /// yet.
    ///
    /// # Panics
    ///
    /// Never in practice: the player is made here where there was none.
    pub(crate) fn player_to_be(&mut self, called: &str) -> &mut Value {
        if !self.player_to_be.iter().any(|(each, _)| each == called) {
            self.player_to_be
                .push((called.to_owned(), json!({ "name": called })));
        }
        &mut self
            .player_to_be
            .iter_mut()
            .find(|(each, _)| each == called)
            .expect("made")
            .1
    }

    /// The player the scenario calls `called`: their name, the tournament they were added to, and
    /// what they are now.
    ///
    /// # Panics
    ///
    /// Where no player called `called` was added.
    pub(crate) fn the_player_made(&mut self, called: &str) -> &mut (String, String, Value) {
        self.players_made
            .iter_mut()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No player called {called} was added."))
    }

    /// The order a player put last in the tournament `called` is given: a step more than the
    /// highest order there is, archived players' included, as the tournament gives one.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or its events cannot be read back as a
    /// tournament, as `HeldTournaments::the_tournament` says.
    fn next_player_order(&self, called: &str) -> i64 {
        self.the_tournament(called)
            .players()
            .iter()
            .map(|player| player.order())
            .max()
            .unwrap_or(0)
            + ORDER_STEP
    }

    /// The player `called` changed as `change` leaves them, said as the whole of what they are now,
    /// as an update says it, at `at`.
    ///
    /// # Panics
    ///
    /// Where no player called `called` was added, or the update cannot be appended, as
    /// `HeldTournaments::append_to` says.
    async fn player_updated(&mut self, called: &str, at: &str, change: impl FnOnce(&mut Value)) {
        let (_, tournament, now) = self.the_player_made(called);
        change(now);
        let tournament = tournament.clone();
        let mut said = now.clone();
        said["createdBy"] = json!(MANAGER);
        said["occurredAt"] = json!(at);
        self.append_to(&tournament, "tournament-player-updated", &said)
            .await;
    }

    /// An event of the player `called` at `at` that says nothing of them but who they are, and
    /// `more`.
    ///
    /// # Panics
    ///
    /// Where no player called `called` was added, `more` is not an object, or the event cannot be
    /// appended, as `HeldTournaments::append_to` says.
    async fn player_event(&mut self, called: &str, name: &str, at: &str, more: &Value) {
        let (_, tournament, now) = self.the_player_made(called);
        let mut said = json!({
            "createdBy": MANAGER,
            "occurredAt": at,
            "playerId": now["playerId"],
        });
        for (field, value) in more.as_object().expect("fields") {
            said[field] = value.clone();
        }
        let tournament = tournament.clone();
        self.append_to(&tournament, name, &said).await;
    }

    /// The player `name` as the players were last read back.
    ///
    /// # Panics
    ///
    /// Where no player called `name` is among those read back.
    pub(crate) fn held_player(&self, name: &str) -> &Value {
        self.players_held
            .iter()
            .find(|held| held["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.players_held))
    }

    /// The site's own id for the player numbered `number` in the list of the sport whose table is
    /// `table` and whose id is kept in `column`.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, or `table` keeps no player numbered `number`.
    pub(crate) async fn ranked_id(&mut self, table: &str, column: &str, number: i32) -> String {
        let standing = self.standing().await;
        let mut connection = standing
            .database
            .pool()
            .acquire()
            .await
            .expect("a connection");
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select {column} from {table} where world_ranking_id = $1"
        )))
        .bind(number)
        .fetch_one(&mut *connection)
        .await
        .expect("a ranked player")
    }
}

/// Keeps the tournament contents read model, standing it up with the others.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `HeldTournaments::standing` says.
#[given(expr = "the tournament contents read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.standing().await;
}

// What a player is to be --------------------------------------------------------------------------

/// Says the player `called` is to have the world ranking name `ranked` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut HeldTournaments, called: String, ranked: String) {
    world.player_to_be(&called)["worldRankingName"] = json!(ranked);
}

/// Says the player `called` is to be tied to the world ranking player whose id is `id` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} is to be tied to the world ranking player whose id is {string}"
)]
fn to_be_tied_to(world: &mut HeldTournaments, called: String, id: String) {
    world.player_to_be(&called)["worldRankingPlayerId"] = json!(id);
}

/// Follows into the tournament `tournament` the rankings renaming the world ranking player whose id
/// is `id` to `name`, as an import that kept the rename would.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the events it records cannot be
/// projected, as `HeldTournaments::done_to` says.
#[given(expr = "the rename of {string} to {string} is followed in {string}")]
async fn the_rename_is_followed_in(
    world: &mut HeldTournaments,
    id: String,
    name: String,
    tournament: String,
) {
    world
        .done_to(&tournament, |each, _, at| {
            // Only players tied to them, as nothing here says who the rankings knew by name.
            each.follow_world_ranking_rename(
                &RenameToFollow {
                    world_ranking_player_id: &id,
                    was: "",
                    name: &name,
                    known_by_name: &[],
                },
                at,
            );
            Ok(())
        })
        .await;
}

/// Says the player `called` is to have the handicap `handicap` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut HeldTournaments, called: String, handicap: String) {
    world.player_to_be(&called)["handicap"] = json!(handicap);
}

/// Says the player `called` is to represent `representing` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to represent {string}")]
fn to_represent(world: &mut HeldTournaments, called: String, representing: String) {
    world.player_to_be(&called)["representing"] = json!(representing);
}

/// Says the player `called` is to fly the flag `flag` when added.
///
/// # Panics
///
/// Never in practice: the player to be is made here, as an object, where there was none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut HeldTournaments, called: String, flag: String) {
    world.player_to_be(&called)["flag"] = json!(flag);
}

// Players added and changed -----------------------------------------------------------------------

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

// The world rankings' players ---------------------------------------------------------------------

/// As the rankings' lists keep a player, with an id of the site's own beside the rankings' number.
///
/// # Panics
///
/// Where the database cannot be reached, or does not take the player.
async fn ranked(
    world: &mut HeldTournaments,
    sport: &str,
    number: i32,
    name: &str,
    country: Option<&str>,
) {
    let standing = world.standing().await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into {sport}_world_ranking_players
           ({sport}_world_ranking_id, world_ranking_id, name, country, changed_at)
         values ($1, $2, $3, $4, now())"
    )))
    .bind(format!("{sport}-world-ranking-id/{}", uuid::Uuid::new_v4()))
    .bind(number)
    .bind(name)
    .bind(country)
    .execute(&standing.database.pool())
    .await
    .expect("ranked");
}

/// Keeps player `number` of the association croquet rankings as `name`.
///
/// # Panics
///
/// As `ranked` does: where the database cannot be reached, or does not take the player.
#[given(expr = "the association croquet rankings know player {int} as {string}")]
async fn association_croquet_knows(world: &mut HeldTournaments, number: i32, name: String) {
    ranked(world, "ac", number, &name, None).await;
}

// From a country of their own until the scenario says which, since the list keeps a country for
// every golf croquet player, and one name is kept once for each country.
/// Keeps player `number` of the golf croquet rankings as `name`.
///
/// # Panics
///
/// As `ranked` does: where the database cannot be reached, or does not take the player.
#[given(expr = "the golf croquet rankings know player {int} as {string}")]
async fn golf_croquet_knows(world: &mut HeldTournaments, number: i32, name: String) {
    let unsaid = format!("unsaid-{number}");
    ranked(world, "gc", number, &name, Some(&unsaid)).await;
}

/// Makes golf croquet player `number` of the rankings from `country`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `HeldTournaments::standing` says, or
/// does not take the change.
#[given(expr = "golf croquet player {int} is from {string}")]
async fn golf_croquet_from(world: &mut HeldTournaments, number: i32, country: String) {
    let standing = world.standing().await;
    sqlx::query("update gc_world_ranking_players set country = $2 where world_ranking_id = $1")
        .bind(number)
        .bind(country)
        .execute(&standing.database.pool())
        .await
        .expect("from");
}

/// Archives player `number` of the association croquet rankings.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `HeldTournaments::standing` says, or
/// does not take the change.
#[given(expr = "the association croquet rankings have archived player {int}")]
async fn association_croquet_archived(world: &mut HeldTournaments, number: i32) {
    let standing = world.standing().await;
    sqlx::query(
        "update ac_world_ranking_players set archived_at = now() where world_ranking_id = $1",
    )
    .bind(number)
    .execute(&standing.database.pool())
    .await
    .expect("archived");
}

// What is held ------------------------------------------------------------------------------------

/// A player as the table of tournament players keeps them, in the order `read_back_of` asks for.
type PlayerRow = (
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
fn players_held(world: &mut HeldTournaments, count: usize) {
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
