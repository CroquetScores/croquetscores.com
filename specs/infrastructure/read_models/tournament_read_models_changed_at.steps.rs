//! The steps of `tournament_read_models_changed_at.feature`, carried out against every read model
//! of tournaments over Postgres. They share the world of the tournaments the read models hold, in
//! `infrastructure/support/read_models/held_tournaments.rs`, and the steps of a competition's
//! players and games, in `infrastructure/support/read_models/kept_games.rs`, and of who has a part
//! in each, in `infrastructure/support/read_models/parts_in_tournaments.rs`, whose words say what a
//! tournament, its competitions and their players are and what is done to them. What is here is
//! every read model stood up together, and what their tables keep of when a row last changed, which
//! is read straight from them, since nothing in the application asks it yet. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
//! section 1).
use crate::held_tournaments;

use cucumber::{World, given, then};
use held_tournaments::{HeldTournaments, millis_of};

/// Every read model of tournaments, each kept in step with every append and made again together.
///
/// # Panics
///
/// Where the scenario's database cannot be reached, or the template it is copied from cannot be
/// made, as `HeldTournaments::standing` says.
#[given(expr = "every read model of tournaments")]
async fn every_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.keeping_search = true;
    world.keeping_addresses = true;
    world.games.keeping = true;
    world.of_accounts.keeping = true;
    world.standing().await;
}

/// The id of what the scenario calls `name` in `made`, among things kept by their name and where
/// they are, as "Sam Someone of Spring Open" or "Sam Someone in Block A of Spring Open". There must
/// be exactly one, since a step that named two would say nothing of which.
///
/// # Panics
///
/// Where not exactly one thing was made called `name`.
fn id_of<'a, T>(made: &'a [(String, T)], name: &str, joined: &str) -> &'a T {
    let prefix = format!("{name} {joined} ");
    let found: Vec<&T> = made
        .iter()
        .filter(|(key, _)| key.starts_with(&prefix))
        .map(|(_, id)| id)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{} things were made called {name}.",
        found.len()
    );
    found[0]
}

/// The id of the tournament created called `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
fn tournament_id(world: &HeldTournaments, name: &str) -> String {
    let (_, id, _) = world
        .made
        .iter()
        .find(|(each, _, _)| each == name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    id.value().to_owned()
}

/// Each kind of row the feature names, by the table it is in, the column that finds it, and the id
/// of what the scenario calls `name` in that column. A tournament's address row is the one of the
/// address it has now, since a tournament renamed still holds the one it had before.
///
/// # Panics
///
/// Where `which` is no kind of row the feature names, or nothing of that kind was made called
/// `name`: no tournament was created, no competition added, not exactly one player or entry made,
/// or, for an address, nothing says what the tournament is to be (as
/// `HeldTournaments::the_to_be_of` does) or it starts on a date too short to have a year (as
/// `ToBe::address` does).
fn row_of(
    world: &mut HeldTournaments,
    which: &str,
    name: &str,
) -> (&'static str, &'static str, String) {
    if which == "address" {
        let address = world.the_to_be_of(name).address();
        return ("tournaments_by_address", "address", address);
    }
    let world = &*world;
    let player = || id_of(&world.games.players, name, "of").value().to_owned();
    match which {
        "part" => (
            "tournaments_by_account",
            "tournament_id",
            tournament_id(world, name),
        ),
        "search name" => (
            "search_by_website_tournament_names",
            "tournament_id",
            tournament_id(world, name),
        ),
        "search competition" | "competition" => {
            let id = world
                .competitions_made
                .iter()
                .find(|made| made.name == name)
                .unwrap_or_else(|| panic!("No competition called {name} was added."))
                .id
                .clone();
            if which == "competition" {
                ("competitions", "competition_id", id)
            } else {
                ("search_by_website_competitions", "competition_id", id)
            }
        }
        "search player" => ("search_by_website_players", "player_id", player()),
        "tournament player" => ("tournament_players", "player_id", player()),
        "entry" => (
            "competition_entries",
            "entry_id",
            id_of(&world.games.entries, name, "in").value().to_owned(),
        ),
        "standing" => (
            "competition_standings",
            "entry_id",
            id_of(&world.games.entries, name, "in").value().to_owned(),
        ),
        "tournament" => ("tournaments", "tournament_id", tournament_id(world, name)),
        "year" => (
            "tournament_years",
            "tournament_id",
            tournament_id(world, name),
        ),
        other => panic!("{other} is no kind of row the feature names."),
    }
}

/// When the one row of that kind of what the scenario calls `name` last changed, in milliseconds,
/// and now as the database has it. A row with no moment, or more than one row, fails the step,
/// since it would then say nothing of when.
///
/// # Panics
///
/// As `row_of` does, where the row named is of nothing made; where the scenario's database cannot
/// be made or reached, as `HeldTournaments::standing` says; where the table cannot be read; and
/// where there is not exactly one row, or the one row has no moment.
async fn moment_of(world: &mut HeldTournaments, which: &str, name: &str) -> (i64, i64) {
    let (table, column, id) = row_of(world, which, name);
    let standing = world.standing().await;
    let held: Vec<(Option<i64>, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select round(extract(epoch from changed_at) * 1000)::bigint,
                round(extract(epoch from now()) * 1000)::bigint
           from {table} where {column} = $1"
    )))
    .bind(&id)
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    assert_eq!(
        held.len(),
        1,
        "The {which} table has {} rows for {name}.",
        held.len()
    );
    let (at, now) = held[0];
    (
        at.unwrap_or_else(|| panic!("The {which} row of {name} has no moment.")),
        now,
    )
}

/// Checks the one row of kind `which` of what the scenario calls `name` last changed at
/// `moment`.
///
/// # Panics
///
/// Where the row cannot be read, as `moment_of` says: nothing of that kind was made called `name`,
/// the database cannot be reached, or there is not exactly one row with a moment; where `moment` is
/// not a moment; or where the row last changed at another moment.
#[then(
    regex = r#"^the (address|part|search name|search competition|search player|tournament player|entry|standing|competition|tournament) row of "([^"]*)" was last changed at "([^"]*)"$"#
)]
async fn last_changed_at(world: &mut HeldTournaments, which: String, name: String, moment: String) {
    let (at, _) = moment_of(world, &which, &name).await;
    assert_eq!(at, millis_of(&moment));
}

// What tells a row that was moved from one that was left where it was, where the moment it was
// moved to is not known to the scenario: now, when it was written.
/// Checks the one row of kind `which` of what the scenario calls `name` last changed after
/// `moment`.
///
/// # Panics
///
/// Where the row cannot be read, as `moment_of` says: nothing of that kind was made called `name`,
/// the database cannot be reached, or there is not exactly one row with a moment; where `moment` is
/// not a moment; or where the row last changed at or before it.
#[then(
    regex = r#"^the (address|tournament|year) row of "([^"]*)" was last changed after "([^"]*)"$"#
)]
async fn last_changed_after(
    world: &mut HeldTournaments,
    which: String,
    name: String,
    moment: String,
) {
    let (at, _) = moment_of(world, &which, &name).await;
    assert!(
        at > millis_of(&moment),
        "The {which} row of {name} last changed at {at}."
    );
}

// Now is the database's, which is what a moment is held no later than.
/// Checks the one row of kind `which` of what the scenario calls `name` last changed no later
/// than the database's now.
///
/// # Panics
///
/// Where the row cannot be read, as `moment_of` says: nothing of that kind was made called `name`,
/// the database cannot be reached, or there is not exactly one row with a moment; or where the row
/// last changed after now.
#[then(
    regex = r#"^the (address|search name|search player|tournament player|entry|tournament|competition|year) row of "([^"]*)" was not last changed in the future$"#
)]
async fn not_last_changed_in_the_future(world: &mut HeldTournaments, which: String, name: String) {
    let (at, now) = moment_of(world, &which, &name).await;
    assert!(
        at <= now,
        "The {which} row of {name} last changed at {at}, after {now}."
    );
}

/// The year the tournament is in, and the one it was in before, where it was in one.
///
/// # Panics
///
/// Where no tournament called `name` was created; where the scenario's database cannot be made or
/// reached, as `HeldTournaments::standing` says; where the table cannot be read; and where it has
/// no row for the tournament.
async fn years_of(world: &mut HeldTournaments, name: &str) -> (i32, Option<i32>) {
    let id = tournament_id(world, name);
    let standing = world.standing().await;
    sqlx::query_as("select year, previous_year from tournament_years where tournament_id = $1")
        .bind(&id)
        .fetch_optional(&mut standing.database.connect().await)
        .await
        .expect("a read")
        .unwrap_or_else(|| panic!("The years table has no row for {name}."))
}

/// Checks the tournament `name` is in `year` and was in no year before it.
///
/// # Panics
///
/// Where the years cannot be read, as `years_of` says: no tournament called `name` was created, the
/// database cannot be reached, or the table has no row for it; or where its years are others.
#[then(expr = "the years of {string} are {int} and no year before")]
async fn years_and_none_before(world: &mut HeldTournaments, name: String, year: i32) {
    assert_eq!(years_of(world, &name).await, (year, None));
}

/// Checks the tournament `name` is in `year` and was in `before` before it.
///
/// # Panics
///
/// Where the years cannot be read, as `years_of` says: no tournament called `name` was created, the
/// database cannot be reached, or the table has no row for it; or where its years are others.
#[then(expr = "the years of {string} are {int} and before that {int}")]
async fn years_and_one_before(world: &mut HeldTournaments, name: String, year: i32, before: i32) {
    assert_eq!(years_of(world, &name).await, (year, Some(before)));
}

/// What the runner carries out of these steps: `tournament_read_models_changed_at.feature`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/tournament_read_models_changed_at.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = HeldTournaments::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world
                                .and_then(|world| world.standing.take())
                                .map(|standing| standing.database)
                            {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
