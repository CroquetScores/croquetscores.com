// What the application's features about the world rankings stand on in Postgres: the players kept on
// the scenario's database, read back from a connection of its own so that only what was committed
// is read, and the import over them, which is registered when the scenario says where the
// administrator is, since that is what it is made with, as the site's is made with its config. Put
// beside the accounts (infrastructure/support/postgres_accounts.rs), whose parts it stands over.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use croquetscores_application::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::error_log::ErrorLog;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayersHandler;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportParts;
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNamesHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::WorldRankingPlayersMatchingHandler;
use croquetscores_application::transactions::Transactions;
use croquetscores_application::world_ranking_lists::{
    ListedPlayer, WorldRankingLists, WorldRankingSport,
};
use croquetscores_infrastructure::postgres_world_ranking_players::PostgresWorldRankingPlayers;
use croquetscores_infrastructure::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use cucumber::given;
use serde_json::Value;
use sqlx::AssertSqlSafe;

use super::{PostgresAccounts, a_mediator, mediator, stood_up};
use crate::accounts::{Accounts, KeepsWorldRankings};
use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;

// Written out rather than made from the sport, as the store writes them.
const fn table_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_players",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_players",
    }
}

// The players, read as anybody would read them.
struct KeptPlayers {
    database: ScenarioDatabase,
}

#[async_trait]
impl KeepsWorldRankings for KeptPlayers {
    async fn names_kept(&self, sport: WorldRankingSport) -> Vec<String> {
        let mut outside = self.database.connect().await;
        sqlx::query_scalar(AssertSqlSafe(format!(
            "select name from {} order by name",
            table_of(sport)
        )))
        .fetch_all(&mut outside)
        .await
        .expect("a read")
    }

    async fn archived(&self, sport: WorldRankingSport, name: &str) -> Option<bool> {
        let mut outside = self.database.connect().await;
        sqlx::query_scalar(AssertSqlSafe(format!(
            "select archived_at is not null from {} where name = $1",
            table_of(sport)
        )))
        .bind(name)
        .fetch_optional(&mut outside)
        .await
        .expect("a read")
    }

    async fn put_in(&self, sport: WorldRankingSport, name: &str) {
        let mut outside = self.database.connect().await;
        let (table, identifier) = (table_of(sport), identifier_of(sport));
        let golf = sport == WorldRankingSport::GolfCroquet;
        sqlx::query(AssertSqlSafe(format!(
            "insert into {table}
               ({identifier}, world_ranking_id, name, changed_at{})
             select '{}-world-ranking-id/' || gen_random_uuid(), next, $1, now(){}
               from (select coalesce(max(world_ranking_id), 0) + 1 as next from {table}) numbered
              where not exists (select 1 from {table} where name = $1)",
            if golf { ", country" } else { "" },
            sport.code(),
            if golf { ", 'england'" } else { "" },
        )))
        .bind(name)
        .execute(&mut outside)
        .await
        .expect("a player put in");
    }

    async fn put_in_from(&self, name: &str, country: &str) {
        let mut outside = self.database.connect().await;
        sqlx::query(
            "insert into gc_world_ranking_players
               (gc_world_ranking_id, world_ranking_id, name, changed_at, country)
             select 'gc-world-ranking-id/' || gen_random_uuid(),
                    coalesce(max(world_ranking_id), 0) + 1, $1, now(), $2
               from gc_world_ranking_players",
        )
        .bind(name)
        .bind(country)
        .execute(&mut outside)
        .await
        .expect("a player put in");
    }

    async fn last_changed_at(&self, sport: WorldRankingSport, name: &str, at: &str) {
        self.set(sport, name, "changed_at = $2::timestamptz", at)
            .await;
    }

    async fn archived_at(&self, sport: WorldRankingSport, name: &str, at: &str) {
        self.set(sport, name, "archived_at = $2::timestamptz", at)
            .await;
    }

    async fn is_from(&self, sport: WorldRankingSport, name: &str, country: &str) {
        self.set(sport, name, "country = $2", country).await;
    }

    async fn numbered(&self, sport: WorldRankingSport, name: &str, number: i64) {
        self.set(
            sport,
            name,
            "world_ranking_id = $2::bigint::integer",
            &number.to_string(),
        )
        .await;
    }

    async fn identifiers(&self, sport: WorldRankingSport, name: &str) -> Vec<String> {
        let mut outside = self.database.connect().await;
        sqlx::query_scalar(AssertSqlSafe(format!(
            "select {} from {} where name = $1",
            identifier_of(sport),
            table_of(sport)
        )))
        .bind(name)
        .fetch_all(&mut outside)
        .await
        .expect("a read")
    }
}

impl KeptPlayers {
    // One thing of a player already put in, changed straight in the table. What is changed is
    // written out by the method that asks, and never taken from the scenario, whose value is bound
    // as text and made what the column holds by the statement.
    async fn set(&self, sport: WorldRankingSport, name: &str, change: &str, value: &str) {
        let mut outside = self.database.connect().await;
        let changed = sqlx::query(AssertSqlSafe(format!(
            "update {} set {change} where name = $1",
            table_of(sport)
        )))
        .bind(name)
        .bind(value)
        .execute(&mut outside)
        .await
        .expect("a player changed")
        .rows_affected();
        assert_eq!(changed, 1, "{name} is not kept just once.");
    }
}

// Written out here as the store writes them, rather than taken from it, so that nothing a scenario
// says is part of a statement and the specs do not lean on the code they hold to account.
const fn identifier_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_id",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_id",
    }
}

// Every error said, in the words a log would have them in: what it says and its details.
struct RecordedErrors(Arc<std::sync::Mutex<Vec<String>>>);

impl ErrorLog for RecordedErrors {
    fn error(&self, message: &str, details: &Value) {
        self.0
            .lock()
            .expect("what was logged")
            .push(format!("{message} {details}"));
    }
}

// The queue, refusing what it is given once the scenario says the administrator cannot be reached.
struct RefusingQueue {
    queue: Arc<dyn EmailQueue>,
    refusing: Arc<AtomicBool>,
}

#[async_trait]
impl EmailQueue for RefusingQueue {
    async fn queue(&self, email: EmailToQueue) -> Result<(), Failure> {
        if self.refusing.load(Ordering::SeqCst) {
            return Err("The queue refused it.".into());
        }
        self.queue.queue(email).await
    }
}

// The reading of the lists, failing as the site itself fails while the scenario says it is broken,
// and reading as it did before once it is mended.
struct BreakableLists {
    lists: Arc<dyn WorldRankingLists>,
    broken: Arc<AtomicBool>,
}

impl BreakableLists {
    fn check(&self) -> Result<(), Failure> {
        if self.broken.load(Ordering::SeqCst) {
            return Err("The reading broke.".into());
        }
        Ok(())
    }
}

#[async_trait]
impl WorldRankingLists for BreakableLists {
    async fn association_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.check()?;
        self.lists.association_croquet_players().await
    }

    async fn golf_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.check()?;
        self.lists.golf_croquet_players().await
    }
}

// The players kept, read back as the scenarios ask, once the scenario has said where the
// administrator is.
fn keeping_the_players(world: &mut Accounts, postgres: &PostgresAccounts) {
    world.world_rankings.keeping = Some(Opaque(Arc::new(KeptPlayers {
        database: postgres.database(),
    })));
}

// Registered when the scenario says who the administrator is, since that is what the handler is made
// with, as the site's is made with its config.
#[given(expr = "the administrator of the site is at {string}")]
async fn the_administrator_of_the_site_is_at(world: &mut Accounts, address: String) {
    let postgres = stood_up(world).await;
    keeping_the_players(world, &postgres);
    let parts = ImportParts {
        // Stood up before this, by the scenario's Background, which is what the import reads.
        lists: Arc::new(BreakableLists {
            lists: Arc::clone(
                &world
                    .world_rankings
                    .lists
                    .as_ref()
                    .expect("There is no fake of the world rankings.")
                    .0,
            ),
            broken: Arc::clone(&world.world_rankings.reading_broken),
        }),
        players: Arc::new(PostgresWorldRankingPlayers::new(Arc::clone(
            &postgres.kept.unit_of_work,
        ))),
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        errors: Arc::new(RecordedErrors(Arc::clone(&world.world_rankings.errors))),
        queue: Arc::new(RefusingQueue {
            queue: Arc::clone(&postgres.kept.keeping.queue) as _,
            refusing: Arc::clone(&world.world_rankings.queue_refusing),
        }),
        administrator: address,
    };
    let importing = ImportWorldRankingPlayersHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        parts.clone(),
    );
    let mediator = mediator(world, "importing the world ranking players");
    mediator.handle_command(importing).expect("registered");
    // The refresh of one sport's names is made of the same parts, as an import is.
    mediator
        .handle_command(RefreshWorldRankingPlayerNamesHandler::new(parts))
        .expect("registered");
}

// Finding the players a name typed may be, in a read-only transaction, over the tables the import
// keeps, as the player dialogs' offers are asked for.
#[given(expr = "the application's finding of world ranking players")]
async fn the_applications_finding_of_world_ranking_players(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    keeping_the_players(world, &postgres);
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(WorldRankingPlayersMatchingHandler::new(Arc::new(
            PostgresWorldRankingPlayers::new(Arc::clone(&postgres.kept.unit_of_work)),
        )))
        .expect("registered");
}

// An app's list of a sport's players, in a read-only transaction, over the tables the import keeps,
// as the API asks for it.
#[given(expr = "the application's world ranking players for apps")]
async fn the_applications_world_ranking_players_for_apps(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    keeping_the_players(world, &postgres);
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(WorldRankingPlayersForAppsHandler::new(Arc::new(
            PostgresWorldRankingPlayers::new(Arc::clone(&postgres.kept.unit_of_work)),
        )))
        .expect("registered");
}
