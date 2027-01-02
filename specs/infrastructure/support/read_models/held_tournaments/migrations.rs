//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! about the migrations of what is held: what was held before each, and what each leaves.

use croquetscores_domain::events::Event;
use cucumber::{given, when};

use super::HeldTournaments;

/// Holds the tournament `name` as played in the region `region`, written straight to the read
/// model, as the projection held a tournament before what its region's code is read as changed.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(expr = "{string} is held as played in the region {string}, as it was before the migration")]
async fn held_in_the_region_before_the_migration(
    world: &mut HeldTournaments,
    name: String,
    region: String,
) {
    let id = world
        .made
        .iter()
        .find(|(made, _, _)| *made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        );
    let standing = world.standing().await;
    sqlx::query("update tournaments set region = $2 where tournament_id = $1")
        .bind(id)
        .bind(region)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that moves Spain's provinces to their communities, as `HeldTournaments::migration_applied`
/// says.
///
/// # Panics
///
/// As `HeldTournaments::migration_applied` does.
#[when("the migration moving Spain's provinces to their communities is applied")]
async fn the_spanish_migration_is_applied(world: &mut HeldTournaments) {
    world
        .migration_applied("-spanish-regions-as-communities.sql")
        .await;
}

impl HeldTournaments {
    /// Applies the migration whose name ends with `ending`, alone, to the scenario's database. Its
    /// database was made from every migration already, so this applies it again to what the scenario has
    /// held since; it is found by the end of its name, so that it is still found when it is numbered
    /// again to follow a migration that landed first.
    ///
    /// # Panics
    ///
    /// Where the migration cannot be found or read, or the database cannot be reached or does not take
    /// it.
    pub async fn migration_applied(&mut self, ending: &str) {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../src/crates/infrastructure/migrations");
        let file = std::fs::read_dir(&directory)
            .expect("the migrations")
            .map(|entry| entry.expect("a migration").path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(ending))
            })
            .unwrap_or_else(|| panic!("No migration's name ends with {ending}."));
        let sql = std::fs::read_to_string(&file).expect("the migration");
        let standing = self.standing().await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&standing.database.pool())
            .await
            .expect("applied");
    }
}

/// Holds nothing of when the tournament `name` was last played, written straight to the read model,
/// as a tournament was held before there was anywhere to keep it.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(expr = "nothing is held of when {string} was last played, as it was before the migration")]
async fn last_played_not_held_before_the_migration(world: &mut HeldTournaments, name: String) {
    let id = world
        .made
        .iter()
        .find(|(made, _, _)| *made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        );
    let standing = world.standing().await;
    sqlx::query("update tournaments set last_played_at = null where tournament_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that holds when each tournament was last played, as `HeldTournaments::migration_applied`
/// says.
///
/// # Panics
///
/// As `HeldTournaments::migration_applied` does.
#[when("the migration holding when each tournament was last played is applied")]
async fn the_last_played_migration_is_applied(world: &mut HeldTournaments) {
    world
        .migration_applied("-tournaments-last-played-at.sql")
        .await;
}

/// The id of the tournament the scenario calls `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
pub(super) fn the_id_of(world: &HeldTournaments, name: &str) -> String {
    world
        .made
        .iter()
        .find(|(made, _, _)| made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        )
}

/// Keeps the events of the tournament `name`, and of each of its competitions, in the events
/// table, each at the version it was handed to the read models with. The read models here are
/// handed events without a store, and the migration counts what the store has kept.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the events.
#[given(expr = "the events of {string} are in the event store")]
async fn events_in_the_store(world: &mut HeldTournaments, name: String) {
    let id = the_id_of(world, &name);
    let mut streams: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .filter(|(made, _, _)| *made == name)
        .map(|(_, id, events)| (id.value().to_owned(), events.clone()))
        .collect();
    streams.extend(
        world
            .games
            .streams
            .iter()
            .filter(|(competition, _)| {
                world
                    .competitions_made
                    .iter()
                    .any(|made| made.id == *competition && made.tournament == name)
            })
            .cloned(),
    );
    assert!(
        streams.iter().any(|(stream, _)| *stream == id),
        "{name} has no stream."
    );
    let standing = world.standing().await;
    for (stream, events) in streams {
        for (version, event) in (1..).zip(&events) {
            sqlx::query(
                "insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)",
            )
            .bind(&stream)
            .bind::<i32>(version)
            .bind(event.name())
            .bind(event.data())
            .execute(&standing.database.pool())
            .await
            .expect("kept");
        }
    }
}

/// Holds nothing of how many events were kept of the tournament `name` or of any of its
/// competitions, written straight to the read model, as they were held before there was anywhere
/// to keep it.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(
    expr = "nothing is held of how many events were kept of {string}, as it was before the migration"
)]
async fn versions_not_held_before_the_migration(world: &mut HeldTournaments, name: String) {
    let id = the_id_of(world, &name);
    let standing = world.standing().await;
    sqlx::query("update tournaments set version = 0 where tournament_id = $1")
        .bind(&id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
    sqlx::query("update competitions set version = 0 where tournament_id = $1")
        .bind(&id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that holds how many events were kept of each tournament and competition,
/// as `HeldTournaments::migration_applied` says.
///
/// # Panics
///
/// As `HeldTournaments::migration_applied` does.
#[when("the migration holding how many events were kept of each tournament is applied")]
async fn the_version_migration_is_applied(world: &mut HeldTournaments) {
    world.migration_applied("-tournaments-version.sql").await;
}
