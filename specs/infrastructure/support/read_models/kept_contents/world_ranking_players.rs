//! The world and steps of what a tournament holds, in `support/read_models/kept_contents.rs`: the
//! world rankings' players.

use crate::held_tournaments::HeldTournaments;
use cucumber::given;

/// As the rankings' lists keep a player, with an id of the site's own beside the rankings' number.
///
/// # Panics
///
/// Where the database cannot be reached, or does not take the player.
pub(super) async fn ranked(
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
