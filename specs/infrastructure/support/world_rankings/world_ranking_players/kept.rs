//! The world and steps of the world rankings' players, in
//! `support/world_rankings/world_ranking_players.rs`: what was kept.

use croquetscores_application::ports::world_rankings::world_ranking_players::RenamedWorldRankingPlayer;
use cucumber::then;
use world_ranking_tables::table_of;

use super::a_tournaments_players::id_of_any_tournament_player;
use super::{Players, sport_called, the_moment_of, world_ranking_tables};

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
pub(super) async fn changed_at(world: &mut Players, sport: String, number: i32, moment: String) {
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
pub(super) async fn archived_at(world: &mut Players, sport: String, number: i32, moment: String) {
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
