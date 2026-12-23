//! What the application's features about the world rankings stand on in Postgres: the players kept
//! on the scenario's database, read back from a connection of its own so that only what was
//! committed is read, and the import over them, which is registered when the scenario says where
//! the administrator is, since that is what it is made with, as the site's is made with its config.
//! Put beside the accounts (`infrastructure/support/postgres/postgres_accounts.rs`), whose parts it
//! stands over.
#[path = "../world_rankings/world_ranking_tables.rs"]
mod world_ranking_tables;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use world_ranking_tables::{identifier_of, table_of};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::world_rankings::following_renames::FollowingRenames;
use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayersHandler;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportParts;
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNamesHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::WorldRankingPlayersMatchingHandler;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_application::ports::email::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_application::ports::logs::error_log::ErrorLog;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListedPlayer, WorldRankingLists, WorldRankingSport,
};
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::postgres::world_ranking_players::PostgresWorldRankingPlayers;
use croquetscores_infrastructure::read_models::tournaments_tied_to::PostgresTournamentsTiedTo;
use cucumber::given;
use serde_json::Value;
use sqlx::AssertSqlSafe;

use super::{PostgresAccounts, a_mediator, mediator, stood_up};
use crate::accounts::{Accounts, KeepsWorldRankings};
use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;

/// The players, read as anybody would read them.
struct KeptPlayers {
    database: ScenarioDatabase,
}

#[async_trait]
impl KeepsWorldRankings for KeptPlayers {
    /// Every name kept for `sport`, archived or not.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says.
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

    /// Whether the player of `sport` called `name` is archived, or nothing where nobody is kept by
    /// it.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says.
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

    /// Puts a player called `name` straight into `sport`'s table, as an import would have left
    /// them, with the next world ranking number and, where the sport has countries, from England.
    /// Nothing where a player of that name is already there.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the player, as
    /// `ScenarioDatabase::connect` says.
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

    /// Puts a golf croquet player called `name` from `country` straight into its table, with the
    /// next world ranking number, whether or not a player of that name is there already.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the player, as
    /// `ScenarioDatabase::connect` says.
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

    /// Changes when the player of `sport` called `name` last changed, straight in the table.
    ///
    /// # Panics
    ///
    /// As `KeptPlayers::set` does: where the database cannot be reached or does not take the
    /// change, or where `name` is not kept just once.
    async fn last_changed_at(&self, sport: WorldRankingSport, name: &str, at: &str) {
        self.set(sport, name, "changed_at = $2::timestamptz", at)
            .await;
    }

    /// Changes when the player of `sport` called `name` was archived, straight in the table.
    ///
    /// # Panics
    ///
    /// As `KeptPlayers::set` does: where the database cannot be reached or does not take the
    /// change, or where `name` is not kept just once.
    async fn archived_at(&self, sport: WorldRankingSport, name: &str, at: &str) {
        self.set(sport, name, "archived_at = $2::timestamptz", at)
            .await;
    }

    /// Changes where the player of `sport` called `name` is from, straight in the table.
    ///
    /// # Panics
    ///
    /// As `KeptPlayers::set` does: where the database cannot be reached or does not take the
    /// change, or where `name` is not kept just once.
    async fn is_from(&self, sport: WorldRankingSport, name: &str, country: &str) {
        self.set(sport, name, "country = $2", country).await;
    }

    /// Changes the world ranking number of the player of `sport` called `name`, straight in the
    /// table.
    ///
    /// # Panics
    ///
    /// As `KeptPlayers::set` does: where the database cannot be reached or does not take the
    /// change, or where `name` is not kept just once.
    async fn numbered(&self, sport: WorldRankingSport, name: &str, number: i64) {
        self.set(
            sport,
            name,
            "world_ranking_id = $2::bigint::integer",
            &number.to_string(),
        )
        .await;
    }

    /// The site's own identifier for each player of `sport` called `name`.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says.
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

    /// The site's own identifier for each golf croquet player called `name` from `country`.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says.
    async fn identifiers_from(&self, name: &str, country: &str) -> Vec<String> {
        let mut outside = self.database.connect().await;
        sqlx::query_scalar(AssertSqlSafe(format!(
            "select {} from {} where name = $1 and country = $2",
            identifier_of(WorldRankingSport::GolfCroquet),
            table_of(WorldRankingSport::GolfCroquet)
        )))
        .bind(name)
        .bind(country)
        .fetch_all(&mut outside)
        .await
        .expect("a read")
    }

    /// Ties a tournament that cannot be read to the association croquet player called `name`, as
    /// a copy of the read model's row of a player tied to them, under an id of its own and a
    /// tournament id that is no tournament's.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the change, as
    /// `ScenarioDatabase::connect` says, or where no tournament's player is tied to them.
    async fn tie_an_unreadable_tournament_to(&self, name: &str) {
        let identifiers = self
            .identifiers(WorldRankingSport::AssociationCroquet, name)
            .await;
        let mut outside = self.database.connect().await;
        sqlx::query(
            "insert into tournament_players
             select (jsonb_populate_record(null::tournament_players, to_jsonb(tied)
                       || jsonb_build_object('player_id', 'player/copied',
                                             'tournament_id', 'no tournament'))).*
               from tournament_players tied
              where world_ranking_player_id = $1
              limit 1",
        )
        .bind(identifiers.first().expect("a player kept by that name"))
        .execute(&mut outside)
        .await
        .expect("a tie made");
    }

    /// The name of the world ranking player, of either sport, that the tournament player whose id
    /// is `player` is kept with, or nothing where they are kept with none.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says, or where no tournament player has that id.
    async fn known_as(&self, player: &str) -> Option<String> {
        let mut outside = self.database.connect().await;
        sqlx::query_scalar(
            "select coalesce(ac.name, gc.name)
               from tournament_players p
               left join ac_world_ranking_players ac using (ac_world_ranking_id)
               left join gc_world_ranking_players gc using (gc_world_ranking_id)
              where p.player_id = $1",
        )
        .bind(player)
        .fetch_one(&mut outside)
        .await
        .expect("a tournament player of that id")
    }
}

impl KeptPlayers {
    /// One thing of a player already put in, changed straight in the table. What is changed is
    /// written out by the method that asks, and never taken from the scenario, whose value is bound
    /// as text and made what the column holds by the statement.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, as `ScenarioDatabase::connect` says, or does not take
    /// the change, as it does not a value the column cannot hold; or where `name` is not kept just
    /// once.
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

/// Every error said, in the words a log would have them in: what it says and its details.
struct RecordedErrors(Arc<std::sync::Mutex<Vec<String>>>);

impl ErrorLog for RecordedErrors {
    /// Keeps `message` and its details, in the words a log would have them in.
    ///
    /// # Panics
    ///
    /// Where a lock on what was logged has been poisoned by a panic while it was held.
    fn error(&self, message: &str, details: &Value) {
        self.0
            .lock()
            .expect("what was logged")
            .push(format!("{message} {details}"));
    }
}

/// The queue, refusing what it is given once the scenario says the administrator cannot be reached.
struct RefusingQueue {
    queue: Arc<dyn EmailQueue>,
    refusing: Arc<AtomicBool>,
}

#[async_trait]
impl EmailQueue for RefusingQueue {
    /// Puts `email` in the queue, in the transaction of the request being served, or refuses it
    /// where the scenario says the administrator cannot be reached.
    ///
    /// # Panics
    ///
    /// Never in practice, as `PostgresEmailQueue::queue` says.
    async fn queue(&self, email: EmailToQueue) -> Result<(), Failure> {
        if self.refusing.load(Ordering::SeqCst) {
            return Err("The queue refused it.".into());
        }
        self.queue.queue(email).await
    }
}

/// The reading of the lists, failing as the site itself fails while the scenario says it is broken,
/// and reading as it did before once it is mended.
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
    /// Every player on association croquet's list, each world ranking number once, or a failure
    /// while the scenario says the reading is broken.
    ///
    /// # Panics
    ///
    /// Never in practice, as `WorldRankingWebsite::association_croquet_players` says.
    async fn association_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.check()?;
        self.lists.association_croquet_players().await
    }

    /// Every player on golf croquet's list, each with their country, or a failure while the
    /// scenario says the reading is broken.
    ///
    /// # Panics
    ///
    /// Never in practice, as `WorldRankingWebsite::golf_croquet_players` says.
    async fn golf_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.check()?;
        self.lists.golf_croquet_players().await
    }
}

/// The players kept, read back as the scenarios ask, once the scenario has said where the
/// administrator is.
fn keeping_the_players(world: &mut Accounts, postgres: &PostgresAccounts) {
    world.world_rankings.keeping = Some(Opaque(Arc::new(KeptPlayers {
        database: postgres.database(),
    })));
}

// Registered when the scenario says who the administrator is, since that is what the handler is made
// with, as the site's is made with its config.
/// Registers the import of the world ranking players, and the refresh of their names, made with the
/// administrator at `address`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// scenario's Background stood up no fake of the world rankings; or where nothing stands in front
/// of the import to send it; or where the import or the refresh was registered already.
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
        renames: Arc::new(FollowingRenames::new(
            PostgresAccounts::tournaments(postgres.projecting()),
            Arc::new(PostgresTournamentsTiedTo::new(Arc::clone(
                &postgres.kept.unit_of_work,
            ))),
            Arc::new(RecordedErrors(Arc::clone(&world.world_rankings.errors))),
        )),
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

/// Finding the players a name typed may be, in a read-only transaction, over the tables the import
/// keeps, as the player dialogs' offers are asked for.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says. Registering is
/// never in practice refused: the mediator is new.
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

/// An app's list of a sport's players, in a read-only transaction, over the tables the import
/// keeps, as the API asks for it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says. Registering is
/// never in practice refused: the mediator is new.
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
