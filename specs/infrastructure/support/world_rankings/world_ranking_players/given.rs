//! The world and steps of the world rankings' players, in
//! `support/world_rankings/world_ranking_players.rs`: players given, and giving them refused.

use croquetscores_application::ports::world_rankings::world_ranking_lists::{ListRefused, Refusal};
use cucumber::{given, then, when};
use world_ranking_tables::table_of;

use super::{Players, player, sport_called, the_moment_of, world_ranking_tables};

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
