//! The steps of what is in a tournament, over the world of the tournaments the read models hold, in
//! `support/read_models/held_tournaments.rs`: players added to and changed in its tournaments, by
//! events made as the tournament would make them; the world rankings' players, written into their
//! tables as their lists keep them; and the players' table read back. Included by the steps of
//! `read_models/tournament_contents.feature`.

// The steps, a module for each part.
#[path = "kept_contents/player_to_be.rs"]
mod player_to_be;
#[path = "kept_contents/players_added.rs"]
mod players_added;
#[path = "kept_contents/what_is_held.rs"]
mod what_is_held;
#[path = "kept_contents/world_ranking_players.rs"]
mod world_ranking_players;

use croquetscores_domain::tournaments::orders::ORDER_STEP;
use cucumber::given;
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
