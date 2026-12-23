//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that read back what the read model holds of a tournament.

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{then, when};
use std::str::FromStr;

use super::across_websites::listed;
use super::{HeldMoments, HeldRow, HeldTournaments};

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    bool,
    Option<i64>,
    bool,
    bool,
    i64,
    i64,
);

/// The days as text, since a day is what is kept, and the moments in milliseconds.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not answer the query.
#[when(expr = "the tournaments are read back")]
async fn read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<Row> = sqlx::query_as(
        "select name, website, to_char(starts, 'YYYY-MM-DD'), to_char(finishes, 'YYYY-MM-DD'),
                address, country, region, sport, archived,
                round(extract(epoch from archived_at) * 1000)::bigint,
                national, international,
                round(extract(epoch from changed_at) * 1000)::bigint,
                round(extract(epoch from created_at) * 1000)::bigint
           from tournaments
          order by name",
    )
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    world.looked_for_a_list = false;
    world.held = rows
        .into_iter()
        .map(
            |(
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                archived_at,
                national,
                international,
                changed_at,
                created_at,
            )| HeldRow {
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                national,
                international,
                moments: Some(HeldMoments {
                    created_at,
                    archived_at,
                    changed_at,
                }),
            },
        )
        .collect();
}

/// Checks `count` tournaments were found, in the list last looked for or in the tables last read
/// back, whichever the scenario last did.
///
/// # Panics
///
/// Where another number was found.
#[then(regex = r"^(\d+) tournaments? (?:is|are) found$")]
fn so_many_are_found(world: &mut HeldTournaments, count: usize) {
    if world.looked_for_a_list {
        assert_eq!(world.listed.len(), count, "{:?}", world.listed);
    } else {
        assert_eq!(world.held.len(), count, "{:?}", world.held);
    }
}

/// Checks the tournament `name` was found, in the list last looked for or in the tables last read
/// back, whichever the scenario last did.
///
/// # Panics
///
/// Where it was not found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found")]
fn is_found(world: &mut HeldTournaments, name: String) {
    if world.looked_for_a_list {
        listed(world, &name);
    } else {
        world.held(&name);
    }
}

/// Checks the tournament `name` is neither among those last read back nor among those last found.
///
/// # Panics
///
/// Where it is among them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not found")]
fn is_not_found(world: &mut HeldTournaments, name: String) {
    let among = world.held.iter().map(|held| &held.name);
    let among_listed = world.listed.iter().map(|listed| &listed.name);
    assert!(
        among.chain(among_listed).all(|found| *found != name),
        "{name} is found: {:?} {:?}",
        world.held,
        world.listed
    );
}

/// Checks the tournament `name` is held as starting on `day`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as starting on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as starting on {string}")]
fn held_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).starts, day);
}

/// Checks the tournament `name` is held as finishing on `day`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as finishing on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as finishing on {string}")]
fn held_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).finishes, day);
}

/// Checks the tournament `name` is held at `address`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held at another
/// address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held at the address {string}")]
fn held_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.held(&name).address, address);
}

/// Checks the tournament `name` is held as played in the country `country`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in
/// another country.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in the country {string}")]
fn held_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(world.held(&name).country, country);
}

/// Checks the tournament `name` is held as played in the region `region`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in
/// another region or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in the region {string}")]
fn held_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    assert_eq!(world.held(&name).region.as_deref(), Some(region.as_str()));
}

/// Checks the tournament `name` is held as played in no region.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in a
/// region.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in no region")]
fn held_in_no_region(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).region, None);
}

/// Checks the tournament `name` is held as for the sport `sport`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as for another
/// sport.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as for the sport {string}")]
fn held_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(world.held(&name).sport, sport);
}

/// Checks the tournament `name` is held as on the website `website`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no website, or where it is held as on another website.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as on the website {string}")]
fn held_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    let held = world.held(&name);
    // A list says nothing of a tournament's website, only the one it was asked of.
    assert!(held.moments.is_some(), "A list says no website of {name}.");
    assert_eq!(held.website, website);
}

/// What is held of a tournament, as the tables were last read back, or as the list last looked for
/// found it, whichever the scenario last did.
///
/// # Panics
///
/// Where the tournament `name` is not among those last read back or last found, as
/// `HeldTournaments::held` and `listed` say.
fn held_or_listed<T>(
    world: &HeldTournaments,
    name: &str,
    of_row: impl Fn(&HeldRow) -> T,
    of_found: impl Fn(&TournamentOfWebsite) -> T,
) -> T {
    if world.looked_for_a_list {
        of_found(listed(world, name))
    } else {
        of_row(world.held(name))
    }
}

/// Checks the tournament `name` is held as national.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// not national.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as national")]
fn held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(held_or_listed(
        world,
        &name,
        |row| row.national,
        |found| found.national
    ));
}

/// Checks the tournament `name` is held as not national.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// national.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not held as national")]
fn not_held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(!held_or_listed(
        world,
        &name,
        |row| row.national,
        |found| found.national
    ));
}

/// Checks the tournament `name` is held as international.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// not international.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as international")]
fn held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(held_or_listed(
        world,
        &name,
        |row| row.international,
        |found| found.international
    ));
}

/// Checks the tournament `name` is held as not international.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// international.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not held as international")]
fn not_held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(!held_or_listed(
        world,
        &name,
        |row| row.international,
        |found| found.international
    ));
}

/// Checks the tournament `name` is held as archived.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived")]
fn held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.held(&name).archived);
}

/// Checks the tournament `name` is held as not archived.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as not archived")]
fn held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.held(&name).archived);
}

/// Checks the tournament `name` is held as archived at `moment`.
///
/// # Panics
///
/// Where `moment` is not a moment, where no tournament called `name` is among those read back,
/// where it was held by a list, which says no moments, or where it is held as archived at another
/// moment or at none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived at {string}")]
fn held_archived_at(world: &mut HeldTournaments, name: String, moment: String) {
    let at = ReadOnlyDate::from_str(&moment.replace('Z', ".000Z")).expect("a moment");
    assert_eq!(
        world.held(&name).moments().archived_at,
        Some(at.to_millis())
    );
}

/// Checks the tournament `name` is held as created at `moment`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, or where it is held as created at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as created at {string}")]
fn held_created_at(world: &mut HeldTournaments, name: String, moment: String) {
    assert_eq!(world.held(&name).moments().created_at, millis_of(&moment));
}

/// Checks the tournament `name` is held as created no later than the database's now.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, where the scenario's database cannot be reached, or where it is held as created
/// later than now.
#[then(expr = "the tournament {string} is held as created no later than now")]
async fn held_created_by_now(world: &mut HeldTournaments, name: String) {
    let at = world.held(&name).moments().created_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at <= now, "{at}");
}

/// Checks the tournament `name` is held as archived at no moment.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, or where it is held as archived at a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived at no moment")]
fn held_archived_at_no_moment(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).moments().archived_at, None);
}

/// Read from the table, since the read models of a website's tournaments answer no question about
/// when a row changed, and a competition's and a game's are read the same way.
///
/// # Panics
///
/// Where no tournament called `name` was created, where `moment` is not a moment, where the
/// scenario's database cannot be made or reached or holds no row of it, or where the row was last
/// changed at another moment.
#[then(expr = "the tournament {string} is held as last changed at {string}")]
async fn held_last_changed_at(world: &mut HeldTournaments, name: String, moment: String) {
    let (_, id, _) = world
        .made
        .iter()
        .find(|(each, _, _)| *each == name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    let id = id.value().to_owned();
    let held = changed_at_held(world, "tournaments", "tournament_id", &id).await;
    assert_eq!(held, millis_of(&moment));
}

/// A moment as a scenario writes it, to the second or to the millisecond, in milliseconds.
///
/// # Panics
///
/// Where `moment` is not a moment.
pub fn millis_of(moment: &str) -> i64 {
    let written = if moment.contains('.') {
        moment.to_owned()
    } else {
        moment.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_str(&written)
        .expect("a moment")
        .to_millis()
}

/// When the row of `table` whose `column` is `id` last changed, in milliseconds.
///
/// # Panics
///
/// Where the database cannot be reached, or `table` holds no row whose `column` is `id`.
pub async fn changed_at_held(
    world: &mut HeldTournaments,
    table: &str,
    column: &str,
    id: &str,
) -> i64 {
    let standing = world.standing().await;
    let held: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select round(extract(epoch from changed_at) * 1000)::bigint
           from {table} where {column} = $1"
    )))
    .bind(id)
    .fetch_optional(&mut standing.database.connect().await)
    .await
    .expect("a read");
    held.unwrap_or_else(|| panic!("Nothing of {id} is held in {table}."))
}

/// Checks the tournament `name` is held as last changed no later than the database's now.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, where the scenario's database cannot be made or reached, or where it was last
/// changed later than now.
#[then(expr = "the tournament {string} is held as last changed no later than now")]
async fn held_last_changed_by_now(world: &mut HeldTournaments, name: String) {
    let at = world.held(&name).moments().changed_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at <= now, "{at}");
}
