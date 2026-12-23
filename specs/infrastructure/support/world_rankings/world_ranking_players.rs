//! The world of the world ranking players kept in Postgres, and its steps: players given as the
//! rankings' list gives them, each keeping made as a request would make it, in a transaction of its
//! own on the scenario's unit of work, on a database of the scenario's own; and what was kept read
//! back from a connection of its own, so that only what was committed is read. Both sports' players
//! are kept by the number the rankings give them, so the steps are the same for either and say
//! which sport they are about. Included by the steps of the feature about keeping them.
#[path = "world_ranking_tables.rs"]
mod world_ranking_tables;

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use world_ranking_tables::{identifier_of, table_of};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListRefused, ListedPlayer, Refusal, WorldRankingSport,
};
use croquetscores_application::ports::world_rankings::world_ranking_players::{
    RenamedWorldRankingPlayer, WorldRankingPlayers,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::world_ranking_players::PostgresWorldRankingPlayers;
use cucumber::{World, given, then, when};
use sqlx::Row;
use tokio::sync::{Barrier, oneshot};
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

/// Stands up what keeps the players, on a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says.
#[given(expr = "the application's world ranking players")]
async fn the_applications_world_ranking_players(world: &mut Players) {
    world.standing().await;
}

/// Sets the moment the next keeping is at.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Players, written: String) {
    world.now = Some(the_moment_of(&written));
}

/// Remembered as the player is first given, for the scenario that asks whether they kept it.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; where the scenario's database cannot be made or reached;
/// where giving the player is refused; or where the player is then not kept.
#[given(
    regex = r#"^the (association croquet|golf croquet) player (\d+) called "([^"]*)"(?: from "([^"]*)")? has been given$"#
)]
async fn has_been_given(
    world: &mut Players,
    sport: String,
    number: i32,
    name: String,
    country: String,
) {
    let sport = sport_called(&sport);
    let country = (!country.is_empty()).then_some(country);
    world
        .keep(sport, vec![player(number, &name, country)])
        .await
        .expect("The players were given.");
    let (identifier, ..) = world.kept_of(sport, number).await;
    world.identifiers.insert((sport, number), identifier);
}

/// Gives the players `one` and `other` of `sport`, each under a name made of their number.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; where the scenario's database cannot be made or reached;
/// or where giving them is refused.
#[given(
    regex = r"^the (association croquet|golf croquet) players (\d+) and (\d+) have been given$"
)]
async fn two_have_been_given(world: &mut Players, sport: String, one: i32, other: i32) {
    world
        .keep(
            sport_called(&sport),
            vec![
                player(one, &format!("Player {one}"), None),
                player(other, &format!("Player {other}"), None),
            ],
        )
        .await
        .expect("The players were given.");
}

/// Gives the player `number` of `sport` called `name`, keeping what it is refused with.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; or where the scenario's database cannot be made or
/// reached.
#[when(
    regex = r#"^the (association croquet|golf croquet) player (\d+) called "([^"]*)"(?: from "([^"]*)")? is given$"#
)]
async fn is_given(world: &mut Players, sport: String, number: i32, name: String, country: String) {
    let country = (!country.is_empty()).then_some(country);
    world
        .attempt(sport_called(&sport), vec![player(number, &name, country)])
        .await;
}

/// Adds the player `number` of `sport` called `name` to those to be given at once.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the (association croquet|golf croquet) player (\d+) called "([^"]*)"(?: from "([^"]*)")? is to be given$"#
)]
fn is_to_be_given(world: &mut Players, sport: String, number: i32, name: String, country: String) {
    let country = (!country.is_empty()).then_some(country);
    world.to_be_given.push(player(number, &name, country));
    world.to_be_given_for = Some(sport_called(&sport));
}

/// Gives every player the scenario said is to be given, at once, keeping what it is refused with.
///
/// # Panics
///
/// Where nobody is to be given; where the scenario named no moment and the system's clock cannot be
/// read as one; or where the scenario's database cannot be made or reached.
#[when(expr = "those to be given are given")]
async fn those_to_be_given_are_given(world: &mut Players) {
    let sport = world.to_be_given_for.expect("Nobody is to be given.");
    let players = std::mem::take(&mut world.to_be_given);
    world.attempt(sport, players).await;
}

/// Gives an empty list of `sport`'s players, keeping what it is refused with.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; or where the scenario's database cannot be made or
/// reached.
#[when(regex = r"^no (association croquet|golf croquet) players are given$")]
async fn no_players_are_given(world: &mut Players, sport: String) {
    world.attempt(sport_called(&sport), Vec::new()).await;
}

/// Gives the players `one` and `other` of `sport`, both called `name`, keeping what it is refused
/// with.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; or where the scenario's database cannot be made or
/// reached.
#[when(
    regex = r#"^the (association croquet|golf croquet) players (\d+) and (\d+) called "([^"]*)" are given$"#
)]
async fn two_called_one_name_are_given(
    world: &mut Players,
    sport: String,
    one: i32,
    other: i32,
    name: String,
) {
    world
        .attempt(
            sport_called(&sport),
            vec![player(one, &name, None), player(other, &name, None)],
        )
        .await;
}

/// Two players already kept are given again by their numbers alone, under the names they have, so
/// that all the scenario varies is who is listed.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where the scenario named no moment and the system's
/// clock cannot be read as one; or where giving them is refused.
#[when(regex = r"^the (association croquet|golf croquet) players (\d+) and (\d+) are given$")]
async fn two_kept_are_given_again(world: &mut Players, sport: String, one: i32, other: i32) {
    let sport = sport_called(&sport);
    let table = table_of(sport);
    let mut outside = world.standing().await.database.connect().await;
    let kept: Vec<(i32, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select world_ranking_id, name from {table} where world_ranking_id = any($1)"
    )))
    .bind(vec![one, other])
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    let players = kept
        .into_iter()
        .map(|(id, name)| player(id, &name, None))
        .collect();
    world
        .keep(sport, players)
        .await
        .expect("The players were given.");
}

/// What giving the players was refused with.
///
/// # Panics
///
/// Where giving the players was not refused, or was refused with something other than a list
/// refused.
fn refused_of(world: &Players) -> &ListRefused {
    world
        .refused
        .as_ref()
        .expect("Giving them was not refused.")
        .downcast_ref::<ListRefused>()
        .expect("Giving them was refused with something other than a list refused.")
}

/// Checks the refusal is of names taken, and names `name` among them.
///
/// # Panics
///
/// Where giving the players was not refused, or was refused with something other than a list
/// refused, or other than names taken, or without `name` among them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal names the name taken {string}")]
fn the_refusal_names_the_name_taken(world: &mut Players, name: String) {
    match refused_of(world).refusal() {
        Refusal::NamesTaken(names) => assert!(names.contains(&name), "Named {names:?}."),
        other => panic!("Expected a name taken, and got {other:?}."),
    }
}

/// Checks giving the players was refused with `code`.
///
/// # Panics
///
/// Where giving the players was not refused, or was refused with something other than a list
/// refused, or with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "giving them is refused with {string}")]
fn giving_them_is_refused_with(world: &mut Players, code: String) {
    assert_eq!(refused_of(world).code(), code);
}

/// Checks the last keeping said it renamed the player `number` of `sport`, and nobody else, to
/// `name`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where the keeping
/// said otherwise.
#[then(
    regex = r#"^the keeping says the (association croquet|golf croquet) player (\d+) was renamed "([^"]*)"$"#
)]
async fn the_keeping_says_renamed(world: &mut Players, sport: String, number: i32, name: String) {
    let (identifier, ..) = world.kept_of(sport_called(&sport), number).await;
    let said: Vec<(&str, &str)> = world
        .renamed
        .iter()
        .map(|renamed| (renamed.id.as_str(), renamed.name.as_str()))
        .collect();
    assert_eq!(said, vec![(identifier.as_str(), name.as_str())]);
}

/// What the last keeping said of renaming the player `number` of `sport`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where the keeping
/// did not say it renamed them.
async fn renamed_of(world: &mut Players, sport: &str, number: i32) -> RenamedWorldRankingPlayer {
    let (identifier, ..) = world.kept_of(sport_called(sport), number).await;
    world
        .renamed
        .iter()
        .find(|renamed| renamed.id == identifier)
        .unwrap_or_else(|| panic!("The keeping did not say player {number} was renamed."))
        .clone()
}

/// Checks the last keeping said the player `number` of `sport` it renamed was called `was`.
///
/// # Panics
///
/// As `renamed_of` says, and where the keeping said they were called otherwise.
#[then(
    regex = r#"^the keeping says the (association croquet|golf croquet) player (\d+) was called "([^"]*)"$"#
)]
async fn the_keeping_says_was_called(world: &mut Players, sport: String, number: i32, was: String) {
    assert_eq!(renamed_of(world, &sport, number).await.was, was);
}

/// Checks the last keeping said the tournament player, or team player, called `name` was kept with
/// the id of the player `number` of `sport`, whom it renamed.
///
/// # Panics
///
/// As `renamed_of` says; where not exactly one tournament player or team player is called `name`;
/// and where the keeping did not say them.
#[then(
    regex = r#"^the keeping says the tournament player "([^"]*)" was kept with the id of the (association croquet|golf croquet) player (\d+)$"#
)]
async fn the_keeping_says_kept_with_the_id(
    world: &mut Players,
    name: String,
    sport: String,
    number: i32,
) {
    let player = id_of_any_tournament_player(world, &name).await;
    let renamed = renamed_of(world, &sport, number).await;
    let said: Vec<&str> = renamed
        .known_by_name
        .iter()
        .map(|known| known.player_id.as_str())
        .collect();
    assert_eq!(said, vec![player.as_str()]);
}

/// Checks the last keeping said no tournament player was kept with the id of the player `number`
/// of `sport`, whom it renamed.
///
/// # Panics
///
/// As `renamed_of` says, and where the keeping said anybody.
#[then(
    regex = r"^the keeping says no tournament player was kept with the id of the (association croquet|golf croquet) player (\d+)$"
)]
async fn the_keeping_says_nobody_kept_with_the_id(world: &mut Players, sport: String, number: i32) {
    assert_eq!(
        renamed_of(world, &sport, number).await.known_by_name,
        Vec::new()
    );
}

/// Checks the last keeping said it renamed nobody.
///
/// # Panics
///
/// Where it said it renamed anybody.
#[then(expr = "the keeping says nobody was renamed")]
fn the_keeping_says_nobody_was_renamed(world: &mut Players) {
    assert_eq!(world.renamed, Vec::new());
}

/// Checks the identifier the player `number` of `sport` is kept with begins `beginning`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where their
/// identifier begins otherwise.
#[then(
    regex = r#"^the (association croquet|golf croquet) player (\d+) has an identifier that begins "([^"]*)"$"#
)]
async fn has_an_identifier_that_begins(
    world: &mut Players,
    sport: String,
    number: i32,
    beginning: String,
) {
    let (identifier, ..) = world.kept_of(sport_called(&sport), number).await;
    assert!(identifier.starts_with(&beginning), "Kept as {identifier}.");
}

/// Checks the player `number` of `sport` is kept with the identifier they had when first given.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where their
/// identifier is another, or none was remembered.
#[then(
    regex = r"^the (association croquet|golf croquet) player (\d+) has the identifier they had$"
)]
async fn has_the_identifier_they_had(world: &mut Players, sport: String, number: i32) {
    let sport = sport_called(&sport);
    let had = world.identifiers.get(&(sport, number)).cloned();
    let (identifier, ..) = world.kept_of(sport, number).await;
    assert_eq!(Some(identifier), had);
}

/// Checks the player `number` of `sport` is kept as from `country`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where they are
/// kept as from somewhere else, or nowhere.
#[then(regex = r#"^the (association croquet|golf croquet) player (\d+) is from "([^"]*)"$"#)]
async fn is_from(world: &mut Players, sport: String, number: i32, country: String) {
    let table = table_of(sport_called(&sport));
    let mut outside = world.standing().await.database.connect().await;
    let kept: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select country from {table} where world_ranking_id = $1"
    )))
    .bind(number)
    .fetch_one(&mut outside)
    .await
    .expect("a read");
    assert_eq!(kept, Some(country));
}

/// Checks the player `number` of `sport` last changed at `moment`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where `moment` is not a moment as the features
/// write one; where the scenario's database cannot be made or reached, or the table cannot be read;
/// where nobody is kept as `number`; or where they changed at another moment.
#[then(regex = r#"^the (association croquet|golf croquet) player (\d+) changed at "([^"]*)"$"#)]
async fn changed_at(world: &mut Players, sport: String, number: i32, moment: String) {
    let (_, changed, _) = world.kept_of(sport_called(&sport), number).await;
    assert_eq!(changed, the_moment_of(&moment).to_millis());
}

/// Checks the player `number` of `sport` was archived at `moment`.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where `moment` is not a moment as the features
/// write one; where the scenario's database cannot be made or reached, or the table cannot be read;
/// where nobody is kept as `number`; or where they were archived at another moment, or are not
/// archived.
#[then(regex = r#"^the (association croquet|golf croquet) player (\d+) archived at "([^"]*)"$"#)]
async fn archived_at(world: &mut Players, sport: String, number: i32, moment: String) {
    let (.., archived) = world.kept_of(sport_called(&sport), number).await;
    assert_eq!(archived, Some(the_moment_of(&moment).to_millis()));
}

/// Checks the player `number` of `sport` is not archived.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; where nobody is kept as `number`; or where they are
/// archived.
#[then(regex = r"^the (association croquet|golf croquet) player (\d+) is not archived$")]
async fn is_not_archived(world: &mut Players, sport: String, number: i32) {
    let (.., archived) = world.kept_of(sport_called(&sport), number).await;
    assert_eq!(archived, None);
}

/// Checks how many of `sport`'s players are not archived.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; or where some other number than `count` are not
/// archived.
#[then(regex = r"^(\d+) (association croquet|golf croquet) players? (?:is|are) not archived$")]
async fn so_many_are_not_archived(world: &mut Players, count: usize, sport: String) {
    let table = table_of(sport_called(&sport));
    let mut outside = world.standing().await.database.connect().await;
    let kept: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select name from {table} where archived_at is null"
    )))
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(kept.len(), count, "Not archived: {kept:?}.");
}

/// Checks a player called `name` is kept among `sport`'s players.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; or where nobody called `name` is kept.
#[then(regex = r#"^"([^"]*)" is kept among the (association croquet|golf croquet) players$"#)]
async fn is_kept(world: &mut Players, name: String, sport: String) {
    let kept = world.names_kept(sport_called(&sport)).await;
    assert!(kept.contains(&name), "Kept {kept:?}.");
}

/// Checks no player called `name` is kept among `sport`'s players.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario's database cannot be made
/// or reached, or the table cannot be read; or where somebody called `name` is kept.
#[then(regex = r#"^"([^"]*)" is not kept among the (association croquet|golf croquet) players$"#)]
async fn is_not_kept(world: &mut Players, name: String, sport: String) {
    let kept = world.names_kept(sport_called(&sport)).await;
    assert!(!kept.contains(&name), "Kept {kept:?}.");
}

// Two keepings at once --------------------------------------------------------------------------

/// Each in a transaction of its own, both underway before either keeps anything, so that they are
/// at once rather than one after the other.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; or where the scenario's database cannot be made or
/// reached.
#[when(
    regex = r#"^the (association croquet|golf croquet) players (\d+) called "([^"]*)" and (\d+) called "([^"]*)" are given at once$"#
)]
async fn given_at_once(
    world: &mut Players,
    sport: String,
    one_number: i32,
    one_name: String,
    other_number: i32,
    other_name: String,
) {
    let sport = sport_called(&sport);
    let at = world.at();
    let standing = world.standing().await;
    let meeting = Arc::new(Barrier::new(2));
    let keeping = |number: i32, name: String| {
        let store = Arc::clone(&standing.store);
        let meeting = Arc::clone(&meeting);
        let unit_of_work = Arc::clone(&standing.unit_of_work);
        async move {
            let players = with_a_country(sport, vec![player(number, &name, None)]);
            unit_of_work
                .in_transaction(|| async move {
                    meeting.wait().await;
                    keep_within(&store, sport, &players, at).await
                })
                .await
        }
    };
    let (one, other) = tokio::join!(
        keeping(one_number, one_name),
        keeping(other_number, other_name)
    );
    world.refusals = [one, other]
        .into_iter()
        .filter_map(Result::err)
        .map(|refused| refused.to_string())
        .collect();
}

/// Checks neither of the keepings made at once was refused.
///
/// # Panics
///
/// Where either was.
#[then(expr = "neither keeping was refused")]
fn neither_was_refused(world: &mut Players) {
    assert_eq!(world.refusals, Vec::<String>::new());
}

/// Kept in a transaction left open until the scenario is over, so that what is read meanwhile is
/// read while it is under way. Let go of before the database is dropped, since the transaction
/// holds a connection of its pool.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; where the scenario's database cannot be made or reached;
/// or where the keeping is refused, or ends, before it is under way.
#[given(
    regex = r#"^the (association croquet|golf croquet) player (\d+) called "([^"]*)" is being given$"#
)]
async fn is_being_given(world: &mut Players, sport: String, number: i32, name: String) {
    let sport = sport_called(&sport);
    let at = world.at();
    let standing = world.standing().await;
    let (let_go, over) = oneshot::channel::<()>();
    let (underway, keeping) = oneshot::channel::<()>();
    let store = Arc::clone(&standing.store);
    let unit_of_work = Arc::clone(&standing.unit_of_work);
    let players = with_a_country(sport, vec![player(number, &name, None)]);
    let transaction = tokio::spawn(async move {
        unit_of_work
            .in_transaction(|| async move {
                keep_within(&store, sport, &players, at).await?;
                let _ = underway.send(());
                let _ = over.await;
                Ok(())
            })
            .await
    });
    keeping.await.expect("The keeping is under way.");
    world.open.push(Open {
        let_go,
        transaction,
    });
}

/// Reads the names of `sport`'s players on a connection of its own.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; or where the scenario's database cannot be
/// made or reached, or the table cannot be read.
#[when(regex = r"^the (association croquet|golf croquet) players are read on another connection$")]
async fn read_on_another_connection(world: &mut Players, sport: String) {
    let sport = sport_called(&sport);
    let names = world.names_kept(sport).await;
    world.read_elsewhere = Some((sport, names));
}

/// Checks `name` was among `sport`'s players read on another connection.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where nothing was read, or what was read was
/// of another sport's players; or where `name` was not among them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^"([^"]*)" is among the (association croquet|golf croquet) players read$"#)]
fn is_among_those_read(world: &mut Players, name: String, sport: String) {
    let (read_of, names) = world.read_elsewhere.as_ref().expect("Nothing was read.");
    assert_eq!(*read_of, sport_called(&sport));
    assert!(names.contains(&name), "Read {names:?}.");
}

// A tournament's players ------------------------------------------------------------------------

// A tournament of `sport` played in `country`, put straight into the tournaments' read model.
async fn a_tournament(connection: &mut sqlx::PgConnection, sport: &str, country: &str) -> String {
    let tournament = format!("tournament/{}", uuid::Uuid::new_v4());
    sqlx::query(
        "insert into tournaments
           (tournament_id, website, name, starts, finishes, address, country, sport, changed_at,
            created_at)
         values ($1, 'croquetscores.com', 'A Tournament', '2026-10-03', '2026-10-04',
                 'Somewhere', $2, $3, now(), now())",
    )
    .bind(&tournament)
    .bind(country)
    .bind(sport)
    .execute(connection)
    .await
    .expect("a tournament");
    tournament
}

/// Put straight into the tables the tournaments' read models keep them in, without the events that
/// would have made them, since what is kept of the rankings' players is what the scenario is about.
/// One tournament to a scenario, and one player of it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not take the tournament or the
/// player.
#[given(
    regex = r#"^a player "([^"]*)"(?: representing "([^"]*)")? of a tournament of the sport "([^"]*)" played in "([^"]*)"$"#
)]
async fn a_player_of_a_tournament(
    world: &mut Players,
    name: String,
    representing: String,
    sport: String,
    country: String,
) {
    let mut connection = world.standing().await.database.connect().await;
    let tournament = a_tournament(&mut connection, &sport, &country).await;
    sqlx::query(
        "insert into tournament_players
           (player_id, tournament_id, name, world_ranking_name, representing)
         values ($1, $2, $3, $3, $4)",
    )
    .bind(format!("tournament-player/{}", uuid::Uuid::new_v4()))
    .bind(&tournament)
    .bind(&name)
    .bind((!representing.is_empty()).then_some(representing))
    .execute(&mut connection)
    .await
    .expect("a player");
}

/// A player of a team, put straight into the read models as `a_player_of_a_tournament` puts a
/// tournament's player: one tournament to a scenario, one team of it, and one player of that.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not take the tournament, the
/// team or the player.
#[given(
    regex = r#"^a player "([^"]*)" of a team of a tournament of the sport "([^"]*)" played in "([^"]*)"$"#
)]
async fn a_player_of_a_team(world: &mut Players, name: String, sport: String, country: String) {
    let mut connection = world.standing().await.database.connect().await;
    let tournament = a_tournament(&mut connection, &sport, &country).await;
    let team = format!("team/{}", uuid::Uuid::new_v4());
    sqlx::query(
        "insert into tournament_teams (team_id, tournament_id, name, short_name, position)
         values ($1, $2, 'A Team', 'AT', 10000)",
    )
    .bind(&team)
    .bind(&tournament)
    .execute(&mut connection)
    .await
    .expect("a team");
    sqlx::query(
        "insert into tournament_team_players
           (player_id, team_id, name, world_ranking_name, position)
         values ($1, $2, $3, $3, 10000)",
    )
    .bind(format!("team-player/{}", uuid::Uuid::new_v4()))
    .bind(&team)
    .bind(&name)
    .execute(&mut connection)
    .await
    .expect("a team player");
}

/// The id of the one tournament player or team player called `name`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or the tables cannot be read; and
/// where not exactly one is called `name`.
async fn id_of_any_tournament_player(world: &mut Players, name: &str) -> String {
    let mut outside = world.standing().await.database.connect().await;
    let ids: Vec<String> = sqlx::query_scalar(
        "select player_id from tournament_players where name = $1
         union all
         select player_id from tournament_team_players where name = $1",
    )
    .bind(name)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(ids.len(), 1, "{name} was not kept once.");
    ids.into_iter().next().expect("one")
}

/// The ids the one tournament player is kept with, a column for each sport.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says;
/// where the table cannot be read; and where not exactly one tournament player is called `name`.
async fn ids_of_tournament_player(
    world: &mut Players,
    name: &str,
) -> (Option<String>, Option<String>) {
    let mut outside = world.standing().await.database.connect().await;
    let rows: Vec<(Option<String>, Option<String>)> = sqlx::query_as(
        "select ac_world_ranking_id, gc_world_ranking_id from tournament_players where name = $1",
    )
    .bind(name)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(rows.len(), 1, "{name} was not kept.");
    rows.into_iter().next().expect("one")
}

/// Checks the tournament player `name` is kept with the id of the player `number` of the sport
/// `said`, in that sport's column alone.
///
/// # Panics
///
/// Where there is no world ranking list for `said`; where the scenario's database cannot be made or
/// reached, or a table cannot be read; where the rankings know no player `number`; where not
/// exactly one tournament player is called `name`; or where they are kept with other ids.
#[then(
    regex = r#"^the tournament player "([^"]*)" is kept with the id of the (association|golf) croquet player (\d+)$"#
)]
async fn is_kept_with_the_id(world: &mut Players, name: String, said: String, number: i32) {
    let sport = sport_called(&said);
    let (table, identifier) = (table_of(sport), identifier_of(sport));
    let mut outside = world.standing().await.database.connect().await;
    let ids: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select {identifier} from {table} where world_ranking_id = $1"
    )))
    .bind(number)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(ids.len(), 1, "The rankings know no player {number}.");
    // Only the sport's own column is filled in.
    let id = ids.into_iter().next();
    let expected = match sport {
        WorldRankingSport::AssociationCroquet => (id, None),
        WorldRankingSport::GolfCroquet => (None, id),
    };
    assert_eq!(ids_of_tournament_player(world, &name).await, expected);
}

/// Checks the tournament player `name` is kept with no world ranking id of either sport.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or the table cannot be read; where not
/// exactly one tournament player is called `name`; or where they are kept with an id.
#[then(regex = r#"^the tournament player "([^"]*)" is kept with no world ranking id$"#)]
async fn is_kept_with_no_id(world: &mut Players, name: String) {
    assert_eq!(ids_of_tournament_player(world, &name).await, (None, None));
}
