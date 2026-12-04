// The steps of rebuild_read_models.feature: every read model the Rust site has, made again against
// Postgres, on a database of the scenario's own. Events are written straight into the events
// table, as the site keeps them, and never projected, so that what a read model holds afterwards
// is what the rebuild made of them. Not a harness of cargo's: cucumber reads the feature and calls
// them, and there are no tests besides (AI.md section 1).
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::rebuild_read_models::{
    ReadModelsRebuild, RebuildProgress, Rebuilding,
};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use serde_json::{Value, json};

// The moment every event happened at.
const AT: &str = "2026-10-13T10:00:00.000Z";
// The key email addresses and Google accounts are hashed with, which is any key at all here.
const KEY: &str = "a key for the scenarios";

#[derive(Debug, Default, World)]
struct Rebuild {
    database: Option<ScenarioDatabase>,
    // The streams of the tournaments and the account the scenario made, the last made last.
    tournaments: Vec<String>,
    account: Option<String>,
    // A tournament in the tournaments read model that no event says there is.
    stray: Option<String>,
    outcome: Option<Result<u64, String>>,
    told: Told,
}

// What the rebuild told of how far it had got.
#[derive(Debug, Default, Clone)]
struct Told {
    streams: Option<u64>,
    done: Vec<u64>,
    // Whether the tournament no event says there is was still in tournaments when the streams were
    // counted.
    stray_still_there: Option<bool>,
}

impl Rebuild {
    async fn database(&mut self) -> &ScenarioDatabase {
        if self.database.is_none() {
            self.database = Some(ScenarioDatabase::create().await);
        }
        self.database.as_ref().expect("made")
    }

    // `name`, saying `said` as well as who made it and when, kept as the `version`th event of
    // `stream`.
    async fn keep(&mut self, stream: &str, version: i32, name: &str, said: Value) {
        let mut data = json!({ "createdBy": "account/00000000-0000-4000-8000-000000000001", "occurredAt": AT });
        data.as_object_mut()
            .expect("an object")
            .extend(said.as_object().expect("an object").clone());
        sqlx::query("insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)")
            .bind(stream)
            .bind(version)
            .bind(name)
            .bind(data)
            .execute(&self.database().await.pool())
            .await
            .expect("kept");
    }

    async fn rows_in(&mut self, table: &str, column: &str, id: &str) -> i64 {
        // The table and column are this file's own, from the step's read model.
        let sql = format!("select count(*) from {table} where {column} = $1");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(&self.database().await.pool())
            .await
            .expect("counted")
    }

    fn tournament(&self) -> String {
        self.tournaments
            .last()
            .expect("No tournament was made.")
            .clone()
    }

    fn stray(&self) -> String {
        self.stray.clone().expect("No such tournament was made.")
    }
}

fn stream_of(kind: &str) -> String {
    format!("{kind}/{}", uuid::Uuid::new_v4())
}

// The table each read model the scenarios name keeps its rows in, and what names a tournament or an
// account in it.
fn table_of(read_model: &str) -> (&'static str, &'static str) {
    match read_model {
        "tournaments" => ("tournaments", "tournament_id"),
        "tournaments by address" => ("tournaments_by_address", "tournament_id"),
        "tournaments by account" => ("tournaments_by_account", "tournament_id"),
        "search by website" => ("search_by_website_tournament_names", "tournament_id"),
        "accounts by email address" => ("accounts_by_email_address", "account_id"),
        _ => panic!("No read model is called {read_model}."),
    }
}

// What the rebuild is told, kept; and whether the tournament no event says there is was still
// there when it was told how many streams there are, asked on the rebuild's own connection, since
// its transaction is the one that would have emptied the table.
struct Telling {
    unit_of_work: Arc<UnitOfWork>,
    stray: Option<String>,
    told: Told,
}

#[async_trait]
impl RebuildProgress for Telling {
    async fn streams(&mut self, total: u64) {
        self.told.streams = Some(total);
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

    async fn stream_done(&mut self, completed: u64) {
        self.told.done.push(completed);
    }
}

// The scene -------------------------------------------------------------------

async fn a_tournament_kept(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world
        .keep(
            &stream,
            1,
            "tournament-created",
            json!({
                "website": "croquetscores.com",
                "name": "Spring Open",
                "starts": "2026-10-03T00:00:00.000Z",
                "finishes": "2026-10-04T00:00:00.000Z",
                "format": "Standard",
                "sport": "ac",
                "country": "au",
                "national": false,
                "international": false,
                "address": format!("2026/ac/spring-open-{}", world.tournaments.len()),
            }),
        )
        .await;
    world.tournaments.push(stream);
}

#[given(expr = "a tournament whose events are kept")]
async fn a_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

#[given(expr = "another tournament whose events are kept")]
async fn another_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

#[given(expr = "the tournament is archived")]
async fn archived(world: &mut Rebuild) {
    let stream = world.tournament();
    world
        .keep(&stream, 2, "tournament-archived", json!({}))
        .await;
}

#[given(expr = "an account whose events are kept")]
async fn an_account(world: &mut Rebuild) {
    let stream = stream_of("account");
    world
        .keep(
            &stream,
            1,
            "account-registered",
            json!({
                "emailAddress": "someone@example.com",
                "emailAddressHash": "a hash of someone's email address",
            }),
        )
        .await;
    world.account = Some(stream);
}

// Written straight into the read model, as nothing on the site writes it, for a row the events
// never said.
#[given(expr = "a tournament in the tournaments read model that no event says there is")]
async fn a_stray(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    sqlx::query(
        "insert into tournaments
           (tournament_id, website, name, starts, finishes, address, country, region, sport,
            national, international, changed_at)
         values ($1, 'croquetscores.com', 'Autumn Open', '2026-10-03', '2026-10-04',
                 '2026/ac/autumn-open', 'au', null, 'ac', false, false, now())",
    )
    .bind(&stream)
    .execute(&world.database().await.pool())
    .await
    .expect("written");
    world.stray = Some(stream);
}

#[given(expr = "a stream holding an event of a kind the site does not know")]
async fn an_unknown_kind(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world.keep(&stream, 1, "no-such-kind", json!({})).await;
}

// Making them again ------------------------------------------------------------

#[when(expr = "every read model is made again")]
async fn made_again(world: &mut Rebuild) {
    let pool = world.database().await.pool();
    let unit_of_work = Arc::new(UnitOfWork::new(pool));
    let rebuild = ReadModelsRebuild::new(
        Arc::clone(&unit_of_work),
        PostgresEventStore::new(Arc::clone(&unit_of_work), SiteEvents),
        Arc::new(KeyedEmailAddressHasher::new(KEY)),
        KEY,
    );
    let mut telling = Telling {
        unit_of_work,
        stray: world.stray.clone(),
        told: Told::default(),
    };
    let outcome: Result<u64, Failure> = rebuild.rebuild(&mut telling).await;
    world.outcome = Some(outcome.map_err(|failure| failure.to_string()));
    world.told = telling.told;
}

// What it made -----------------------------------------------------------------

fn read(world: &Rebuild) -> u64 {
    match world.outcome.as_ref().expect("Nothing was made again.") {
        Ok(events) => *events,
        Err(failure) => panic!("The rebuild failed: {failure}"),
    }
}

#[then(regex = r"^the tournament is in (.+)$")]
async fn the_tournament_is_in(world: &mut Rebuild, read_model: String) {
    read(world);
    let (table, column) = table_of(&read_model);
    let tournament = world.tournament();
    assert!(world.rows_in(table, column, &tournament).await > 0);
}

#[then(expr = "the account is in accounts by email address")]
async fn the_account_is_in(world: &mut Rebuild) {
    read(world);
    let (table, column) = table_of("accounts by email address");
    let account = world.account.clone().expect("No account was made.");
    assert_eq!(world.rows_in(table, column, &account).await, 1);
}

#[then(expr = "that tournament is not in tournaments")]
async fn the_stray_is_not_in(world: &mut Rebuild) {
    read(world);
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        0
    );
}

#[then(expr = "that tournament is in tournaments")]
async fn the_stray_is_in(world: &mut Rebuild) {
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        1
    );
}

#[then(expr = "the rebuild was told there are {int} streams")]
fn told_streams(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.streams, Some(count));
}

#[then(expr = "that tournament was still in tournaments when the streams were counted")]
fn still_there_when_counted(world: &mut Rebuild) {
    read(world);
    assert_eq!(world.told.stray_still_there, Some(true));
}

#[then(expr = "the rebuild was told {int} streams were done, one after another")]
fn told_done(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.done, (1..=count).collect::<Vec<u64>>());
}

#[then(expr = "the rebuild read {int} events")]
fn read_events(world: &mut Rebuild, count: u64) {
    assert_eq!(read(world), count);
}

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

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Rebuild::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| world.database.take()) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/rebuild_read_models.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
