//! The steps of `read_models/rebuild.feature`: every read model the site has, made again against
//! Postgres, on a database of the scenario's own. An account's events are appended through the
//! site's store, sealed as the site seals them; every other event is written straight into the
//! events table, as the site keeps it, which lets a scenario say where the database holds it. None
//! is projected, so that what a read model holds afterwards is what the rebuild made of them. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).

// The steps, each part of what the feature says in a module of its own.
#[path = "support/rebuild/made.rs"]
mod made;
#[path = "support/rebuild/made_again.rs"]
mod made_again;
#[path = "support/rebuild/noted.rs"]
mod noted;
#[path = "support/rebuild/scene.rs"]
mod scene;
#[path = "support/rebuild/told.rs"]
mod told;
#[path = "support/rebuild/written.rs"]
mod written;

use crate::database;

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use croquetscores_infrastructure::read_models::rebuild::{RebuildProgress, StreamsAndEvents};
use cucumber::World;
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

// Making them again ------------------------------------------------------------

// What it made -----------------------------------------------------------------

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
