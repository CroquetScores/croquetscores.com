//! The steps of `read_models/rebuild.feature`: every read model the site has, made again against
//! Postgres, on a database of the scenario's own. An account's events are appended through the
//! site's store, sealed as the site seals them; every other event is written straight into the
//! events table, as the site keeps it, which lets a scenario say where the database holds it. None
//! is projected, so that what a read model holds afterwards is what the rebuild made of them. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).
use crate::database;

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::event_store::EventStore;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use croquetscores_infrastructure::read_models::rebuild::{
    ReadModelsRebuild, RebuildProgress, Rebuilding, StreamsAndEvents, tables_made_again,
};
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use serde_json::{Value, json};

/// The moment every event happened at.
const AT: &str = "2026-10-13T10:00:00.000Z";
/// The key email addresses and Google accounts are hashed with, which is any key at all here.
const KEY: &str = "a key for the scenarios";
/// The site's key the accounts' own keys are kept with, which is any key at all here.
const SITE_KEY: &str = "a site key for the scenarios";
/// Who did whatever a scenario says was done.
const BY: &str = "account/00000000-0000-4000-8000-000000000001";
/// The id the world rankings' player is given.
const RANKED: &str = "ac-world-ranking-player/the-one-named";

#[derive(Debug, Default, World)]
struct Rebuild {
    database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    /// How many events each stream holds, so that the next is kept as the one after.
    versions: HashMap<String, i32>,
    /// The streams the scenario made, the last made last.
    tournaments: Vec<String>,
    account: Option<String>,
    competition: Option<String>,
    /// The player the competition's player is entered as, which is the line of its standings.
    entered: Option<String>,
    /// Every player entered in the competition, the first first.
    entries: Vec<String>,
    note: Option<String>,
    commentary: Option<String>,
    players: HashMap<String, String>,
    /// A tournament in the tournaments read model that no event says there is.
    stray: Option<String>,
    analysing_every: Option<u64>,
    outcome: Option<Result<u64, String>>,
    told: Told,
}

/// What the rebuild told of how far it had got.
#[derive(Debug, Default, Clone)]
struct Told {
    counted: Option<StreamsAndEvents>,
    /// What was done each time it was told, in the order it was told.
    done: Vec<StreamsAndEvents>,
    /// Whether the tournament no event says there is was still in tournaments when the streams were
    /// counted.
    stray_still_there: Option<bool>,
    /// How many tournaments Postgres had been told of each time the rebuild said what was done.
    tournaments: Vec<f32>,
    /// What sending the writes kept back failed with, where it was this that sent them.
    sending_failed: Option<String>,
}

fn stream_of(kind: &str) -> String {
    format!("{kind}/{}", uuid::Uuid::new_v4())
}

/// `said`, with who did it and when.
///
/// # Panics
///
/// Where `said` is not a JSON object.
fn stamped(said: &Value) -> Value {
    let mut data = json!({ "createdBy": BY, "occurredAt": AT });
    data.as_object_mut()
        .expect("an object")
        .extend(said.as_object().expect("an object").clone());
    data
}

impl Rebuild {
    /// The scenario's database, made the first time it is asked for, with a unit of work on it.
    ///
    /// # Panics
    ///
    /// Where the database cannot be made, as `ScenarioDatabase::create` says.
    async fn database(&mut self) -> &ScenarioDatabase {
        if self.database.is_none() {
            let database = ScenarioDatabase::create().await;
            self.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
            self.database = Some(database);
        }
        self.database.as_ref().expect("made")
    }

    /// The unit of work on the scenario's database, made with the database.
    ///
    /// # Panics
    ///
    /// As `Rebuild::database` does.
    async fn unit_of_work(&mut self) -> Arc<UnitOfWork> {
        self.database().await;
        Arc::clone(self.unit_of_work.as_ref().expect("made"))
    }

    /// The site's store, sealing an account's events as the site does.
    ///
    /// # Panics
    ///
    /// Never in practice: the site key is there and not only spaces, and an HMAC takes a key of any
    /// length, as `AccountKeys::new` says.
    fn store(unit_of_work: &Arc<UnitOfWork>) -> PostgresEventStore<SiteEvents> {
        let keys = AccountKeys::new(Arc::clone(unit_of_work), Some(SITE_KEY)).expect("the keys");
        let sealing = AccountEventSealing::new(Arc::new(keys), Arc::clone(unit_of_work));
        PostgresEventStore::sealed(Arc::clone(unit_of_work), SiteEvents, Arc::new(sealing))
    }

    fn next_version(&mut self, stream: &str) -> i32 {
        let version = self.versions.entry(stream.to_owned()).or_default();
        *version += 1;
        *version
    }

    /// `name`, saying `said`, written straight into the events table as the next event of `stream`.
    ///
    /// # Panics
    ///
    /// As `Rebuild::keep_as` does.
    async fn keep(&mut self, stream: &str, name: &str, said: &Value) {
        let version = self.next_version(stream);
        self.keep_as(stream, version, name, said).await;
    }

    /// `name`, saying `said`, written straight into the events table as event `version` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Where `said` is not a JSON object, where the scenario's database cannot be made, as
    /// `ScenarioDatabase::create` says, or where the database does not take the event, as it does
    /// not one whose version `stream` already has.
    async fn keep_as(&mut self, stream: &str, version: i32, name: &str, said: &Value) {
        sqlx::query("insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)")
            .bind(stream)
            .bind(version)
            .bind(name)
            .bind(stamped(said))
            .execute(&self.database().await.pool())
            .await
            .expect("kept");
    }

    /// `name`, saying `said`, appended to the account's stream through the site's store, which
    /// seals what is personal in it.
    ///
    /// # Panics
    ///
    /// Where no account was made, where `said` is not a JSON object or not what an event called
    /// `name` says, where the store does not append it, or as `Rebuild::database` does. Otherwise
    /// never in practice: only where `Event::from_stored` does, and it says why it does not.
    async fn append_to_account(&mut self, name: &str, said: &Value) {
        let account = self.account.clone().expect("No account was made.");
        let expected = u64::try_from(self.next_version(&account) - 1).expect("a version");
        let event = Event::from_stored(name, &stamped(said)).expect("an event");
        let unit_of_work = self.unit_of_work().await;
        let store = Self::store(&unit_of_work);
        unit_of_work
            .in_transaction(|| async { store.append_events(&account, expected, &[event]).await })
            .await
            .expect("appended");
    }

    /// Runs `sql` on the scenario's database, with `values` bound to it in order.
    ///
    /// # Panics
    ///
    /// Where the database does not take the statement, or where the scenario's database cannot be
    /// made, as `ScenarioDatabase::create` says.
    async fn write(&mut self, sql: &str, values: &[&str]) {
        let pool = self.database().await.pool();
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()));
        for value in values {
            query = query.bind(*value);
        }
        query.execute(&pool).await.expect("written");
    }

    /// How many rows of `table` have `value` in `column`.
    ///
    /// # Panics
    ///
    /// Where the database does not take the query, as it does not a table or column it lacks, or
    /// where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
    async fn rows_in(&mut self, table: &str, column: &str, value: &str) -> i64 {
        // The table and column are this file's own, from the step's read model.
        let sql = format!("select count(*) from {table} where {column} = $1");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(value)
            .fetch_one(&self.database().await.pool())
            .await
            .expect("counted")
    }

    /// The one value `sql` finds, with `value` bound to it.
    ///
    /// # Panics
    ///
    /// Where the query finds no row, or the database does not take it, or where the scenario's
    /// database cannot be made, as `ScenarioDatabase::create` says.
    async fn one<T>(&mut self, sql: &str, value: &str) -> T
    where
        T: for<'row> sqlx::Decode<'row, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
    {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .bind(value)
            .fetch_one(&self.database().await.pool())
            .await
            .expect("found")
    }

    /// The stream of the last tournament made.
    ///
    /// # Panics
    ///
    /// Where no tournament was made.
    fn tournament(&self) -> String {
        self.tournaments
            .last()
            .expect("No tournament was made.")
            .clone()
    }

    /// The stream of the account made.
    ///
    /// # Panics
    ///
    /// Where no account was made.
    fn account(&self) -> String {
        self.account.clone().expect("No account was made.")
    }

    /// The tournament no event says there is.
    ///
    /// # Panics
    ///
    /// Where no such tournament was made.
    fn stray(&self) -> String {
        self.stray.clone().expect("No such tournament was made.")
    }

    /// The player entered in the competition.
    ///
    /// # Panics
    ///
    /// Where no player was entered.
    fn entered(&self) -> String {
        self.entered.clone().expect("No player was entered.")
    }
}

/// What the rebuild is told, kept; and, asked on the rebuild's own connection, since its
/// transaction is the one that would have emptied the table, whether the tournament no event says
/// there is was still there when it was told how many streams there are, and how many tournaments
/// Postgres had been told of each time it said what was done. That is asked whatever the scenario
/// says of how often Postgres is told, so that how often it is told when nothing is said can be
/// seen.
struct Telling {
    unit_of_work: Arc<UnitOfWork>,
    stray: Option<String>,
    told: Told,
}

#[async_trait]
impl RebuildProgress for Telling {
    /// Told how many streams and events there are, before any read model is touched.
    ///
    /// # Panics
    ///
    /// Where the rebuild's unit of work holds no transaction, or the database does not count the
    /// tournaments; neither happens while the rebuild is going.
    async fn counted(&mut self, total: StreamsAndEvents) {
        self.told.counted = Some(total);
        if let Some(stray) = &self.stray {
            let mut connection = self.unit_of_work.connection().expect("the connection");
            let found: i64 =
                sqlx::query_scalar("select count(*) from tournaments where tournament_id = $1")
                    .bind(stray)
                    .fetch_one(connection.get())
                    .await
                    .expect("counted");
            self.told.stray_still_there = Some(found == 1);
        }
    }

    /// Told, as each hundred streams has been handed to every read model, how many streams and
    /// events are done. Asked once what the rebuild has kept back is sent, since the rebuild
    /// batches its writes and this is asked in every scenario, not only those that watch the
    /// analysis.
    ///
    /// # Panics
    ///
    /// Where the rebuild's unit of work holds no transaction, what it kept back cannot be sent, or
    /// the database does not say how many tournaments it has been told of; none of which happens
    /// while the rebuild is going.
    async fn done(&mut self, completed: StreamsAndEvents) {
        self.told.done.push(completed);
        // Asking for the connection sends what the rebuild kept back, so a write that fails fails
        // here, where it cannot be answered with, and the rebuild goes on to fail at its next
        // statement. What it failed with is kept, as the failure the rebuild would have said had
        // it sent them itself.
        let mut connection = match self.unit_of_work.connection_after_sending().await {
            Ok(connection) => connection,
            Err(failure) => {
                self.told.sending_failed.get_or_insert(failure.to_string());
                return;
            }
        };
        let told: f32 =
            sqlx::query_scalar("select reltuples from pg_class where relname = 'tournaments'")
                .fetch_one(connection.get())
                .await
                .expect("told");
        self.told.tournaments.push(told);
    }
}

// The scene -------------------------------------------------------------------

/// A tournament, kept straight in the events table.
///
/// # Panics
///
/// As `Rebuild::keep` does.
async fn a_tournament_kept(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    let address = format!("2026/ac/spring-open-{}", world.tournaments.len());
    world
        .keep(
            &stream,
            "tournament-created",
            &json!({
                "website": "croquetscores.com",
                "name": "Spring Open",
                "starts": "2026-10-03T00:00:00.000Z",
                "finishes": "2026-10-04T00:00:00.000Z",
                "format": "Standard",
                "sport": "ac",
                "country": "au",
                "national": false,
                "international": false,
                "address": address,
            }),
        )
        .await;
    world.tournaments.push(stream);
}

/// Keeps a tournament straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "a tournament whose events are kept")]
async fn a_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

/// Keeps another tournament straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "another tournament whose events are kept")]
async fn another_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

/// Keeps `count` tournaments straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "{int} tournaments whose events are kept")]
async fn many_tournaments(world: &mut Rebuild, count: usize) {
    for _ in 0..count {
        a_tournament_kept(world).await;
    }
}

/// Archives the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "the tournament is archived")]
async fn archived(world: &mut Rebuild) {
    let stream = world.tournament();
    world.keep(&stream, "tournament-archived", &json!({})).await;
}

/// The tournament's events written again, the archiving first, so that the database holds them in
/// the order they were not kept in.
///
/// # Panics
///
/// Where no tournament was made, or its creation cannot be read back, or where the scenario's
/// database does not take the events written again.
#[given(expr = "the tournament is archived, with its event held before the event that created it")]
async fn archived_held_first(world: &mut Rebuild) {
    let stream = world.tournament();
    let created: Value = world
        .one(
            "select data from events where stream_id = $1 and version = 1",
            &stream,
        )
        .await;
    world
        .write("delete from events where stream_id = $1", &[&stream])
        .await;
    world
        .keep_as(&stream, 2, "tournament-archived", &json!({}))
        .await;
    world
        .keep_as(&stream, 1, "tournament-created", &created)
        .await;
    world.versions.insert(stream, 2);
}

/// Registers an account through the site's store.
///
/// # Panics
///
/// As `Rebuild::append_to_account` does: where the scenario's database cannot be made, or the
/// store does not append the event.
#[given(expr = "an account whose events are kept")]
async fn an_account(world: &mut Rebuild) {
    world.account = Some(stream_of("account"));
    world
        .append_to_account(
            "account-registered",
            &json!({
                "emailAddress": "someone@example.com",
                "emailAddressHash": "a hash of someone's email address",
            }),
        )
        .await;
}

/// Confirms the account's email address, naming it `name`.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account's email address is confirmed with the name {string}")]
async fn confirmed(world: &mut Rebuild, name: String) {
    world
        .append_to_account("account-email-address-confirmed", &json!({ "name": name }))
        .await;
}

/// Links a Google account to the account.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account links a Google account")]
async fn links_google(world: &mut Rebuild) {
    world
        .append_to_account(
            "account-google-account-linked",
            &json!({ "subject": "a Google account's subject" }),
        )
        .await;
}

/// Has the account make an API key.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account makes an API key")]
async fn makes_a_key(world: &mut Rebuild) {
    world
        .append_to_account(
            "account-api-key-created",
            &json!({
                "keyId": stream_of("api-key"),
                "keyHash": "a hash of the key",
                "label": "The scoreboard",
                "scope": "read",
                "perMinute": 60,
                "perDay": 1000,
            }),
        )
        .await;
}

/// Gives the account the role `role`.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account is given the role {string}")]
async fn given_a_role(world: &mut Rebuild, role: String) {
    world
        .append_to_account("account-role-added", &json!({ "role": role }))
        .await;
}

/// Writes the world rankings' player `name` straight into the rankings' table, as keeping the
/// rankings' players does.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "a player of the world rankings called {string}")]
async fn ranked(world: &mut Rebuild, name: String) {
    world
        .write(
            "insert into ac_world_ranking_players
               (name, ac_world_ranking_id, world_ranking_id, changed_at)
             values ($1, $2, 1, now())",
            &[&name, RANKED],
        )
        .await;
}

/// Adds the player `name` to the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "the player {string} is added to the tournament")]
async fn player_added(world: &mut Rebuild, name: String) {
    let stream = world.tournament();
    let player = stream_of("tournament-player");
    world
        .keep(
            &stream,
            "tournament-player-added",
            &json!({
                "playerId": player,
                "name": name,
                "slug": name.to_lowercase().replace(' ', "-"),
                "worldRankingName": name,
                "order": 1,
            }),
        )
        .await;
    world.players.insert(name, player);
}

/// Adds a manager note on the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a manager note on the tournament")]
async fn a_note(world: &mut Rebuild) {
    let stream = stream_of("manager-note");
    let tournament = world.tournament();
    world
        .keep(
            &stream,
            "manager-note-added",
            &json!({
                "tournamentId": tournament,
                "title": "Lawns",
                "description": "Lawn 3 is closed.",
                "slug": "lawns",
            }),
        )
        .await;
    world.note = Some(stream);
}

/// Starts a commentary on the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a commentary on the tournament")]
async fn a_commentary(world: &mut Rebuild) {
    let stream = stream_of("commentary");
    let tournament = world.tournament();
    world
        .keep(
            &stream,
            "commentary-started",
            &json!({
                "tournamentId": tournament,
                "title": "The final",
                "slug": "the-final",
                "writer": BY,
            }),
        )
        .await;
    world.commentary = Some(stream);
}

/// A block of the tournament, each match the best of 1 and its tie break the usual one, said by the
/// tournament's stream as the site keeps it.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a block of the tournament")]
async fn a_block(world: &mut Rebuild) {
    let stream = stream_of("competition");
    let tournament = world.tournament();
    world
        .keep(
            &tournament,
            "tournament-block-added",
            &json!({
                "competitionId": stream,
                "name": "Block A",
                "slug": "block-a",
                "order": 1000,
                "bestOf": 1,
                "rounds": 1,
                "handicap": false,
                "drawsAllowed": false,
                "worldRankings": false,
                "tieBreak": "net-games-net-hoops-who-beat-who",
            }),
        )
        .await;
    world.competition = Some(stream);
}

/// Enters a player in the block, said by the competition's own stream, as the site keeps it.
///
/// # Panics
///
/// As `player_entered` does: where no competition was made, or the scenario's database cannot be
/// made or does not take the event.
#[given(expr = "a player entered in the block")]
async fn a_player_in_the_block(world: &mut Rebuild) {
    player_entered(world).await;
}

/// Makes a competition with a player entered in it.
///
/// # Panics
///
/// As `Rebuild::keep` does: where the scenario's database cannot be made, or does not take the
/// event.
#[given(expr = "a competition with a player entered")]
async fn a_competition(world: &mut Rebuild) {
    world.competition = Some(stream_of("competition"));
    player_entered(world).await;
}

/// A player entered in the competition made, kept straight in the events table, after those
/// entered before.
///
/// # Panics
///
/// Where no competition was made, or as `Rebuild::keep` does.
async fn player_entered(world: &mut Rebuild) {
    let stream = world.competition.clone().expect("No competition was made.");
    let entered = stream_of("competition-player");
    world
        .keep(
            &stream,
            "competition-player-entered",
            &json!({
                "playerId": entered,
                "tournamentPlayerId": stream_of("tournament-player"),
                "order": world.entries.len() + 1,
            }),
        )
        .await;
    world.entries.push(entered.clone());
    world.entered = Some(entered);
}

/// Enters a second player in the block.
///
/// # Panics
///
/// As `player_entered` does.
#[given(expr = "another player entered in the block")]
async fn another_player_in_the_block(world: &mut Rebuild) {
    player_entered(world).await;
}

/// A game of the block won by the first player entered over the second, said by the
/// competition's own stream.
///
/// # Panics
///
/// Where no competition was made, or fewer than two players entered in it, or as `Rebuild::keep`
/// does.
async fn game_played(world: &mut Rebuild) {
    let stream = world.competition.clone().expect("No competition was made.");
    let [winner, loser, ..] = world.entries.as_slice() else {
        panic!("Two players were not entered.");
    };
    let said = json!({
        "gameId": stream_of("game"),
        "winnerId": winner,
        "winnerScore": "26",
        "loserId": loser,
        "loserScore": "17",
        "winnerMarked": false,
    });
    world.keep(&stream, "competition-game-added", &said).await;
}

/// A game of the block between its two players.
///
/// # Panics
///
/// As `game_played` does.
#[given(expr = "a game of the block between the two players")]
async fn a_game(world: &mut Rebuild) {
    game_played(world).await;
}

/// A second game of the block between its two players.
///
/// # Panics
///
/// As `game_played` does.
#[given(expr = "another game of the block between the two players")]
async fn another_game(world: &mut Rebuild) {
    game_played(world).await;
}

// Each row written to a table the rebuild fills notes the table, when the message that wrote it
// arrived, which is the same moment for every statement of one message and another for the next,
// and the transaction it was written in, which is the rebuild's. So how many messages a table was
// written in, and how many times its rows were written in each rebuild, are read from what was
// noted, with nothing put between the rebuild and its connection. Noted for each row rather than
// for each statement, since an insert that updates the row it finds instead is noted by Postgres
// as both an insert and an update, and is one write of one row. Noted in a schema of its own, so
// that it is not a table the rebuild fills.
const NOTING: &str = "create schema noted;
    create table noted.writes (table_name text not null, sent_at timestamptz not null,
                               made_in bigint not null);
    create function noted.write() returns trigger language plpgsql as $$
      begin
        insert into noted.writes values (tg_table_name, statement_timestamp(), txid_current());
        return null;
      end $$";

/// Notes, for every table the rebuild fills, each row written to it, the message that wrote it and
/// the transaction it was written in.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the triggers.
#[given(expr = "the messages the writes are sent in are noted")]
async fn messages_noted(world: &mut Rebuild) {
    let mut connection = world.database().await.connect().await;
    sqlx::raw_sql(NOTING)
        .execute(&mut connection)
        .await
        .expect("noting");
    let tables = tables_made_again(&mut connection)
        .await
        .expect("the tables");
    for table in tables {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "create trigger noted after insert or update or delete on {table}
               for each row execute function noted.write()"
        )))
        .execute(&mut connection)
        .await
        .expect("a trigger");
    }
}

/// Has the database refuse every player entered in a competition, as it refuses a write that
/// breaks one of its rules.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the trigger.
#[given(expr = "the database refuses to keep a player entered in a competition")]
async fn refuses_entries(world: &mut Rebuild) {
    let mut connection = world.database().await.connect().await;
    sqlx::raw_sql(
        "create function refused() returns trigger language plpgsql as $$
           begin
             raise exception 'The scenario refuses it.';
           end $$;
         create trigger refused before insert on competition_entries
           for each row execute function refused()",
    )
    .execute(&mut connection)
    .await
    .expect("refusing");
}

/// An entry and a line of the standings for it, written straight in, with figures no event says: a
/// player who has played two matches and won one, in a competition whose players are level. The
/// line goes with its entry, by the key.
///
/// # Panics
///
/// As `Rebuild::write` does.
async fn standings_for(world: &mut Rebuild, competition: &str, entered: &str) {
    world
        .write(
            "insert into competition_entries
               (entry_id, competition_id, tournament_player_id, position, changed_at)
             values ($1, $2, $3, 1, now())",
            &[entered, competition, &stream_of("tournament-player")],
        )
        .await;
    world
        .write(
            "insert into competition_standings
               (entry_id, rank, played, won, net_hoops, changed_at)
             values ($1, 1, 2, 1, 5, now())",
            &[entered],
        )
        .await;
    world
        .write(
            "insert into competition_standings_kept
               (competition_id, level_on_matches_won, changed_at)
             values ($1, true, now())",
            &[competition],
        )
        .await;
}

/// Writes a line of the standings for the player entered that no event says.
///
/// # Panics
///
/// Where no competition was made, or no player entered in it, or as `Rebuild::write` does.
#[given(expr = "standings of the competition that no event says")]
async fn standings_kept(world: &mut Rebuild) {
    let competition = world.competition.clone().expect("No competition was made.");
    let entered = world.entered();
    standings_for(world, &competition, &entered).await;
}

/// Writes a line of the standings for a player of a competition that no event says there is.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "the standings of a player no event says was entered")]
async fn standings_of_nobody(world: &mut Rebuild) {
    let competition = stream_of("competition");
    let entered = stream_of("competition-player");
    standings_for(world, &competition, &entered).await;
    world.competition = Some(competition);
    world.entered = Some(entered);
}

/// Writes a tournament straight into the read model, as nothing on the site writes it, for a row
/// the events never said.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "a tournament in the tournaments read model that no event says there is")]
async fn a_stray(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world
        .write(
            "insert into tournaments
               (tournament_id, website, name, starts, finishes, address, country, region, sport,
                national, international, changed_at, created_at)
             values ($1, 'croquetscores.com', 'Autumn Open', '2026-10-03', '2026-10-04',
                     '2026/ac/autumn-open', 'au', null, 'ac', false, false, now(), now())",
            &[&stream],
        )
        .await;
    world.stray = Some(stream);
}

/// Keeps a stream holding an event of a kind the site does not know.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "a stream holding an event of a kind the site does not know")]
async fn an_unknown_kind(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world.keep(&stream, "no-such-kind", &json!({})).await;
}

#[given(expr = "the rebuild is to tell Postgres what has been written every {int} streams")]
fn analysing_every(world: &mut Rebuild, streams: u64) {
    world.analysing_every = Some(streams);
}

// Making them again ------------------------------------------------------------

/// Makes every read model again, keeping what the rebuild answered and was told.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
/// `ReadModelsRebuild::rebuild` and `Telling`'s methods do, which is never in practice.
#[when(expr = "every read model is made again")]
async fn made_again(world: &mut Rebuild) {
    let unit_of_work = world.unit_of_work().await;
    let mut rebuild = ReadModelsRebuild::new(
        Arc::clone(&unit_of_work),
        Rebuild::store(&unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(KEY)),
        KEY,
    );
    if let Some(streams) = world.analysing_every {
        rebuild = rebuild.analysing_every(streams);
    }
    let mut telling = Telling {
        unit_of_work,
        stray: world.stray.clone(),
        told: Told::default(),
    };
    let outcome: Result<u64, Failure> = rebuild.rebuild(&mut telling).await;
    let sending_failed = telling.told.sending_failed.clone();
    world.outcome =
        Some(outcome.map_err(|failure| sending_failed.unwrap_or_else(|| failure.to_string())));
    world.told = telling.told;
}

/// Makes every read model again, as a scenario stands on rather than asks about.
///
/// # Panics
///
/// As `made_again` does, and where the rebuild failed.
#[given(expr = "every read model has been made again")]
async fn made_before(world: &mut Rebuild) {
    made_again(world).await;
    read(world);
}

// What it made -----------------------------------------------------------------

/// How many events the rebuild made the read models again from.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed.
fn read(world: &Rebuild) -> u64 {
    match world.outcome.as_ref().expect("Nothing was made again.") {
        Ok(events) => *events,
        Err(failure) => panic!("The rebuild failed: {failure}"),
    }
}

/// What each read model holds of what the events of the outline's scene say, found where it keeps
/// it.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no tournament was made, or the
/// account, competition, note or commentary the read model holds was not; where `read_model` is not
/// one the steps know; where the database cannot be asked; or where the read model holds nothing of
/// it.
#[then(regex = r"^(.+) holds what the events say$")]
async fn holds_what_the_events_say(world: &mut Rebuild, read_model: String) {
    read(world);
    let tournament = world.tournament();
    let (table, column, value) = match read_model.as_str() {
        "accounts by email address" => ("accounts_by_email_address", "account_id", world.account()),
        "account names" => ("account_names", "account_id", world.account()),
        "accounts by Google account" => {
            ("accounts_by_google_account", "account_id", world.account())
        }
        "accounts by API key" => ("accounts_by_api_key", "account_id", world.account()),
        "accounts by role" => ("accounts_by_role", "account_id", world.account()),
        "confirmed accounts" => ("confirmed_accounts", "account_id", world.account()),
        "tournaments" => ("tournaments", "tournament_id", tournament),
        "tournaments by address" => ("tournaments_by_address", "tournament_id", tournament),
        "tournaments by account" => ("tournaments_by_account", "tournament_id", tournament),
        "search by website" => (
            "search_by_website_tournament_names",
            "tournament_id",
            tournament,
        ),
        "tournament contents" => ("tournament_players", "tournament_id", tournament),
        "competition games" => (
            "competition_entries",
            "competition_id",
            world.competition.clone().expect("a competition"),
        ),
        "manager notes by tournament" => (
            "manager_notes_by_tournament",
            "note_id",
            world.note.clone().expect("a note"),
        ),
        "commentaries by tournament" => (
            "commentaries_by_tournament",
            "commentary_id",
            world.commentary.clone().expect("a commentary"),
        ),
        _ => panic!("No read model is called {read_model}."),
    };
    assert!(
        world.rows_in(table, column, &value).await > 0,
        "{read_model} holds nothing of it."
    );
}

/// Checks the player `name` has the world rankings' id.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was added called
/// `name`, or has no row; or where the player has another id or none.
#[then(expr = "the player {string} has the world rankings' id")]
async fn has_the_ranked_id(world: &mut Rebuild, name: String) {
    read(world);
    let player = world.players.get(&name).expect("a player").clone();
    let id: Option<String> = world
        .one(
            "select ac_world_ranking_id from tournament_players where player_id = $1",
            &player,
        )
        .await;
    assert_eq!(id.as_deref(), Some(RANKED));
}

/// Checks the account is named `name`.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no account was made, or it has no
/// name; or where it is named otherwise.
#[then(expr = "the account is named {string}")]
async fn is_named(world: &mut Rebuild, name: String) {
    read(world);
    let account = world.account();
    let named: String = world
        .one(
            "select name from account_names where account_id = $1",
            &account,
        )
        .await;
    assert_eq!(named, name);
}

/// Checks the last tournament made is archived.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no tournament was made, or it is
/// not in tournaments; or where it is not archived.
#[then(expr = "the tournament is archived")]
async fn is_archived(world: &mut Rebuild) {
    read(world);
    let tournament = world.tournament();
    let archived: bool = world
        .one(
            "select archived from tournaments where tournament_id = $1",
            &tournament,
        )
        .await;
    assert!(archived, "The tournament is not archived.");
}

/// Checks the player's line of the standings says they have played nothing.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was entered, or has
/// no line of the standings; or where the line says they have played.
#[then(expr = "the player's line of the standings says they have played nothing")]
async fn line_as_the_events_say(world: &mut Rebuild) {
    read(world);
    let entered = world.entered();
    let line: (i32, i32, i32) = sqlx::query_as(
        "select played, won, net_hoops from competition_standings where entry_id = $1",
    )
    .bind(&entered)
    .fetch_optional(&world.database().await.pool())
    .await
    .expect("read")
    .expect("The player has no line of the standings.");
    assert_eq!(line, (0, 0, 0));
}

/// Checks the competition is said to have nobody level on matches won.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no competition was made, or its
/// standings are not said to be kept; or where it is said to have players level.
#[then(expr = "the competition is said to have nobody level")]
async fn nobody_level(world: &mut Rebuild) {
    read(world);
    let competition = world.competition.clone().expect("a competition");
    let level: bool = world
        .one(
            "select level_on_matches_won from competition_standings_kept
              where competition_id = $1",
            &competition,
        )
        .await;
    assert!(!level);
}

/// Checks the competition is not said to have its standings kept.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no competition was made; or
/// where its standings are said to be kept.
#[then(expr = "the competition is not said to have its standings kept")]
async fn standings_not_kept(world: &mut Rebuild) {
    read(world);
    let competition = world.competition.clone().expect("a competition");
    assert_eq!(
        world
            .rows_in("competition_standings_kept", "competition_id", &competition)
            .await,
        0
    );
}

/// Checks the player no event says was entered has no line of the standings.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was entered; or where
/// the player has a line.
#[then(expr = "that player has no line of the standings")]
async fn no_line(world: &mut Rebuild) {
    read(world);
    let entered = world.entered();
    assert_eq!(
        world
            .rows_in("competition_standings", "entry_id", &entered)
            .await,
        0
    );
}

/// Checks the tournament no event says there is is not in tournaments.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no such tournament was made; or
/// where it is still there.
#[then(expr = "that tournament is not in tournaments")]
async fn the_stray_is_not_in(world: &mut Rebuild) {
    read(world);
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        0
    );
}

/// Checks the tournament no event says there is is in tournaments.
///
/// # Panics
///
/// Where no such tournament was made, or the database cannot be asked, or it is not there.
#[then(expr = "that tournament is in tournaments")]
async fn the_stray_is_in(world: &mut Rebuild) {
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        1
    );
}

/// Checks tournaments holds `count` tournaments.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where the database cannot be asked; or
/// where it holds another number.
#[then(expr = "there are {int} tournaments in tournaments")]
async fn so_many_tournaments(world: &mut Rebuild, count: i64) {
    read(world);
    let found: i64 = sqlx::query_scalar("select count(*) from tournaments")
        .fetch_one(&world.database().await.pool())
        .await
        .expect("counted");
    assert_eq!(found, count);
}

/// Checks the rebuild was told there are `count` streams.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was told another number,
/// or none.
#[then(expr = "the rebuild was told there are {int} streams")]
fn told_streams(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.counted.map(|total| total.streams), Some(count));
}

/// Checks the rebuild was told there are `count` events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was told another number,
/// or none.
#[then(expr = "the rebuild was told there are {int} events")]
fn told_events(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.counted.map(|total| total.events), Some(count));
}

/// Checks the tournament no event says there is was still there when the streams were counted.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was gone by then.
#[then(expr = "that tournament was still in tournaments when the streams were counted")]
fn still_there_when_counted(world: &mut Rebuild) {
    read(world);
    assert_eq!(world.told.stray_still_there, Some(true));
}

/// Checks the rebuild said what was done `count` times.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it said so another number of
/// times.
#[then(regex = r"^the rebuild was told how far it had got (\d+) times?$")]
fn told_how_far(world: &mut Rebuild, count: usize) {
    read(world);
    assert_eq!(world.told.done.len(), count, "{:?}", world.told.done);
}

/// Checks the first, the second or the last thing the rebuild said was done is `count` streams, or
/// events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it said nothing was done at that
/// place, or another number; or where the step names something other than streams or events, or
/// another place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild was (first|next|last) told (\d+) (streams|events) were done$")]
fn told_done_at(world: &mut Rebuild, place: String, count: u64, what: String) {
    read(world);
    let done = &world.told.done;
    let told = match place.as_str() {
        "first" => done.first(),
        "next" => done.get(1),
        _ => done.last(),
    }
    .unwrap_or_else(|| panic!("It was told {done:?}."));
    let of = match what.as_str() {
        "streams" => told.streams,
        _ => told.events,
    };
    assert_eq!(of, count, "It was told {done:?}.");
}

/// How many tournaments Postgres had been told of when the rebuild said `done` streams were done.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where the rebuild never said that
/// many were done.
fn told_of_at(world: &Rebuild, done: u64) -> f32 {
    read(world);
    let told = &world.told;
    told.done
        .iter()
        .position(|each| each.streams == done)
        .and_then(|place| told.tournaments.get(place).copied())
        .unwrap_or_else(|| panic!("It never said {done} streams were done: {:?}", told.done))
}

/// Checks how many tournaments Postgres had been told of when the rebuild said `done` streams were
/// done.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it never said that many were
/// done; or where Postgres had been told of another number.
#[then(
    regex = r"^Postgres had been told of (\d+) tournaments when (\d+) streams were said to be done$"
)]
fn told_of_when(world: &mut Rebuild, tournaments: f32, done: u64) {
    assert_eq!(told_of_at(world, done), tournaments);
}

/// Checks Postgres had been told of no tournaments when the rebuild said `done` streams were done:
/// either never told of the table since it was emptied, which it says as -1, or told of it while it
/// was empty.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it never said that many were
/// done; or where Postgres had been told of some tournaments.
#[then(
    regex = r"^Postgres had been told of no tournaments when (\d+) streams were said to be done$"
)]
fn told_of_none_when(world: &mut Rebuild, done: u64) {
    let told = told_of_at(world, done);
    assert!(told <= 0.0, "Postgres had been told of {told} tournaments");
}

/// Checks the games of the block were written in `count` messages.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the games were written in another number of messages.
#[then(regex = r"^the block's games were written in (\d+) messages?$")]
async fn games_written_in(world: &mut Rebuild, count: i64) {
    read(world);
    let messages: i64 = sqlx::query_scalar(
        "select count(distinct sent_at) from noted.writes where table_name = 'competition_games'",
    )
    .fetch_one(&world.database().await.pool())
    .await
    .expect("counted");
    assert_eq!(messages, count);
}

/// Checks the tournament's players were written in `count` messages.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the players were written in another number of messages.
#[then(regex = r"^the tournament's players were written in (\d+) messages?$")]
async fn players_written_in(world: &mut Rebuild, count: i64) {
    read(world);
    let messages: i64 = sqlx::query_scalar(
        "select count(distinct sent_at) from noted.writes where table_name = 'tournament_players'",
    )
    .fetch_one(&world.database().await.pool())
    .await
    .expect("counted");
    assert_eq!(messages, count);
}

/// How many times rows of `table` were written in each rebuild, the first rebuild first.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or what was written was not noted.
async fn written_to_in_each(world: &mut Rebuild, table: &str) -> Vec<i64> {
    sqlx::query_scalar(
        "select count(*) from noted.writes where table_name = $1
          group by made_in order by made_in",
    )
    .bind(table)
    .fetch_all(&world.database().await.pool())
    .await
    .expect("counted")
}

/// Checks the block's games were written `count` times, all told, where the scenario made every
/// read model again once.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the games were written another number of times.
#[then(regex = r"^the block's games were written to (\d+) times?$")]
async fn games_written_to(world: &mut Rebuild, count: i64) {
    read(world);
    assert_eq!(
        written_to_in_each(world, "competition_games").await,
        vec![count]
    );
}

/// Checks the block, the scenario's only competition, was written as many times in the last rebuild
/// as in the one before it.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted,
/// or was not made again twice; or where the two wrote it different numbers of times.
#[then(expr = "the block was written to as often as when it was made before")]
async fn block_written_to_as_often(world: &mut Rebuild) {
    read(world);
    let each = written_to_in_each(world, "competitions").await;
    assert_eq!(each.len(), 2, "Made again {} times.", each.len());
    assert_eq!(each[0], each[1]);
}

/// Checks what the rebuild failed with names `words`.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild did not fail or failed without naming `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the rebuild failed naming {string}")]
fn failed_naming(world: &mut Rebuild, words: String) {
    match world.outcome.as_ref().expect("Nothing was made again.") {
        Ok(_) => panic!("The rebuild did not fail."),
        Err(failure) => assert!(failure.contains(&words), "It failed with {failure}."),
    }
}

/// Checks the rebuild read `count` events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed, or read another number of events.
#[then(expr = "the rebuild read {int} events")]
fn read_events(world: &mut Rebuild, count: u64) {
    assert_eq!(read(world), count);
}

/// Checks the rebuild failed.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild did not fail.
#[then(expr = "the rebuild fails")]
fn fails(world: &mut Rebuild) {
    assert!(
        world
            .outcome
            .as_ref()
            .expect("Nothing was made again.")
            .is_err(),
        "The rebuild did not fail."
    );
}

/// What the runner carries out of these steps: `read_models/rebuild.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/rebuild.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = Rebuild::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| world.database.take()) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
