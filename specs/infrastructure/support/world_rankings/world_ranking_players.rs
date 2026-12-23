//! The world of the world ranking players kept in Postgres, and its steps: players given as the
//! rankings' list gives them, each keeping made as a request would make it, in a transaction of its
//! own on the scenario's unit of work, on a database of the scenario's own; and what was kept read
//! back from a connection of its own, so that only what was committed is read. Both sports' players
//! are kept by the number the rankings give them, so the steps are the same for either and say
//! which sport they are about. Included by the steps of the feature about keeping them.

// The steps, a module for each part.
#[path = "world_ranking_players/a_tournaments_players.rs"]
mod a_tournaments_players;
#[path = "world_ranking_players/given.rs"]
mod given;
#[path = "world_ranking_players/kept.rs"]
mod kept;
#[path = "world_ranking_players/two_keepings.rs"]
mod two_keepings;

#[path = "world_ranking_tables.rs"]
mod world_ranking_tables;

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use world_ranking_tables::{identifier_of, table_of};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListedPlayer, WorldRankingSport,
};
use croquetscores_application::ports::world_rankings::world_ranking_players::{
    RenamedWorldRankingPlayer, WorldRankingPlayers,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::world_ranking_players::PostgresWorldRankingPlayers;
use cucumber::World;
use sqlx::Row;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::database::ScenarioDatabase;

/// The store, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    store: Arc<PostgresWorldRankingPlayers>,
}

/// A keeping left open until the scenario is over, so that what is read meanwhile is read while it
/// is under way.
struct Open {
    let_go: oneshot::Sender<()>,
    transaction: JoinHandle<Result<(), Failure>>,
}

#[derive(Default, World)]
pub struct Players {
    pub standing: Option<Standing>,
    /// The moment the next keeping is at, where the scenario said.
    now: Option<ReadOnlyDate>,
    /// What came of the keepings made at once.
    refusals: Vec<String>,
    /// What was read on another connection, and of which sport's players.
    read_elsewhere: Option<(WorldRankingSport, Vec<String>)>,
    /// The players a scenario has said are to be given, all at once, and whose sport's list they
    /// are.
    to_be_given: Vec<ListedPlayer>,
    to_be_given_for: Option<WorldRankingSport>,
    /// What giving players was refused with, where it was.
    refused: Option<Failure>,
    /// The players the last keeping said it renamed, where it was not refused.
    renamed: Vec<RenamedWorldRankingPlayer>,
    /// The identifier each player had when last asked, by their sport and their world ranking
    /// number.
    identifiers: HashMap<(WorldRankingSport, i32), String>,
    open: Vec<Open>,
}

impl std::fmt::Debug for Players {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Players")
            .field("to_be_given", &self.to_be_given)
            .field("refused", &self.refused)
            .finish_non_exhaustive()
    }
}

/// The world ranking list's sport the feature calls `name`.
///
/// # Panics
///
/// Where there is no world ranking list for `name`.
fn sport_called(name: &str) -> WorldRankingSport {
    match name {
        "association croquet" | "association" => WorldRankingSport::AssociationCroquet,
        "golf croquet" | "golf" => WorldRankingSport::GolfCroquet,
        _ => panic!("There is no world ranking list for {name}."),
    }
}

/// The moment `written`, as the features write one, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one, without the milliseconds.
fn the_moment_of(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment")
}

fn player(world_ranking_id: i32, name: &str, country: Option<String>) -> ListedPlayer {
    ListedPlayer {
        world_ranking_id,
        name: name.to_owned(),
        country,
    }
}

/// A golf croquet player given no country by the scenario is from England, which a scenario that
/// does not mind says nothing of. Association croquet's players have none.
fn with_a_country(sport: WorldRankingSport, players: Vec<ListedPlayer>) -> Vec<ListedPlayer> {
    if sport == WorldRankingSport::AssociationCroquet {
        return players;
    }
    players
        .into_iter()
        .map(|each| ListedPlayer {
            country: each.country.or_else(|| Some("england".to_owned())),
            ..each
        })
        .collect()
}

impl Players {
    /// What keeps the players, on a database of the scenario's own, made the first time anything
    /// asks.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says.
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            let store = Arc::new(PostgresWorldRankingPlayers::new(Arc::clone(&unit_of_work)));
            self.standing = Some(Standing {
                database,
                unit_of_work,
                store,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    /// The moment the scenario named, or now by the system's clock.
    ///
    /// # Panics
    ///
    /// Where the scenario named no moment and the system's clock is before 1970, or further from it
    /// than a moment can be.
    fn at(&self) -> ReadOnlyDate {
        self.now.unwrap_or_else(|| {
            let milliseconds = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("a clock")
                .as_millis();
            ReadOnlyDate::from_millis(i64::try_from(milliseconds).expect("a moment"))
                .expect("a moment")
        })
    }

    /// `players` kept in a transaction of its own, as a request would keep them.
    ///
    /// # Panics
    ///
    /// As `at` does, where the system's clock cannot be read as a moment; and where the scenario's
    /// database cannot be made or reached, as `ScenarioDatabase::create` says. What keeps them
    /// panics never in practice, as `PostgresWorldRankingPlayers::keep_association_croquet` says:
    /// the tables of countries make countries.
    async fn keep(
        &mut self,
        sport: WorldRankingSport,
        players: Vec<ListedPlayer>,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
        let at = self.at();
        let players = with_a_country(sport, players);
        let standing = self.standing().await;
        let store = Arc::clone(&standing.store);
        standing
            .unit_of_work
            .in_transaction(|| async move { keep_within(&store, sport, &players, at).await })
            .await
    }

    /// The same, where what it is refused with is what the scenario is about.
    ///
    /// # Panics
    ///
    /// As `keep` does: where the clock cannot be read as a moment, or the scenario's database
    /// cannot be made or reached.
    async fn attempt(&mut self, sport: WorldRankingSport, players: Vec<ListedPlayer>) {
        // Each attempt's own, so that a step cannot be passed by what an earlier one said.
        (self.renamed, self.refused) = match self.keep(sport, players).await {
            Ok(renamed) => (renamed, None),
            Err(refused) => (Vec::new(), Some(refused)),
        };
    }

    /// Every connection's work is over before the database is dropped, which waits on them.
    pub async fn finish(&mut self) {
        for open in self.open.drain(..) {
            let _ = open.let_go.send(());
            let _ = open.transaction.await;
        }
    }

    /// What is kept of one player, read from a connection of its own: their identifier, and when
    /// they changed and were archived, in milliseconds.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says;
    /// where the table cannot be read; and where nobody is kept as `world_ranking_id`.
    async fn kept_of(
        &mut self,
        sport: WorldRankingSport,
        world_ranking_id: i32,
    ) -> (String, i64, Option<i64>) {
        let (table, identifier) = (table_of(sport), identifier_of(sport));
        let mut outside = self.standing().await.database.connect().await;
        let row = sqlx::query(sqlx::AssertSqlSafe(format!(
            "select {identifier} as identifier,
                    (extract(epoch from changed_at) * 1000)::bigint as changed_at,
                    (extract(epoch from archived_at) * 1000)::bigint as archived_at
               from {table} where world_ranking_id = $1"
        )))
        .bind(world_ranking_id)
        .fetch_optional(&mut outside)
        .await
        .expect("a read")
        .unwrap_or_else(|| panic!("Nobody is kept as {world_ranking_id}."));
        (
            row.get("identifier"),
            row.get("changed_at"),
            row.get("archived_at"),
        )
    }

    /// The names of every player kept on the list for `sport`, in order.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says,
    /// or the table cannot be read.
    async fn names_kept(&mut self, sport: WorldRankingSport) -> Vec<String> {
        let table = table_of(sport);
        let mut outside = self.standing().await.database.connect().await;
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select name from {table} order by name"
        )))
        .fetch_all(&mut outside)
        .await
        .expect("a read")
    }
}

/// Kept in the transaction underway, which the caller has begun.
///
/// # Panics
///
/// Never in practice, as `PostgresWorldRankingPlayers::keep_association_croquet` says: the tables
/// of countries make countries.
async fn keep_within(
    store: &PostgresWorldRankingPlayers,
    sport: WorldRankingSport,
    players: &[ListedPlayer],
    at: ReadOnlyDate,
) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
    match sport {
        WorldRankingSport::AssociationCroquet => store.keep_association_croquet(players, at).await,
        WorldRankingSport::GolfCroquet => store.keep_golf_croquet(players, at).await,
    }
}
