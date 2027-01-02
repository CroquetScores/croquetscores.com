//! The steps of the people of each website, over the world of the tournaments the read models hold,
//! in `support/read_models/held_tournaments.rs`, beside the steps of what a search finds, in
//! `support/read_models/kept_search.rs`, which keeps them: the people read back, two tournaments
//! changed at the same moment, a search and a person's page asked for with how much each read, and
//! the migration that keeps the people. Included by the steps of
//! `read_models/people_by_website.feature` and `read_models/search_by_website.feature`.
use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::websites::searching::SearchByWebsite as Asked;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::database::unit_of_work::{AtTheEnd, UnitOfWork};
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use cucumber::{given, then, when};
use serde_json::json;
use sqlx::PgConnection;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::oneshot;

use crate::held_tournaments::{Changing, HeldTournaments, PersonKept, TableRead};

/// Whoever manages, where nothing turns on it.
const MANAGER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

/// Every change is made at the same moment.
const AT: &str = "2026-09-26T10:00:00.000Z";

/// The website every tournament is on unless a scenario says otherwise.
const WEBSITE: &str = "croquetscores.com";

/// How long a change may take to be made, or to come to wait for another, before the scenario is
/// failed: far longer than either takes, so that only one that never will is given up on.
const LONG_ENOUGH: Duration = Duration::from_secs(20);

/// Has the people of each website kept, with what they are worked out of, and the read models stood
/// up in the scenario's database.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `HeldTournaments::standing` says.
#[given(expr = "the read model of people")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.keeping_search = true;
    world.standing().await;
}

// What is kept ------------------------------------------------------------------------------------

/// Reads back every person kept, of every website.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the table cannot be read.
#[when(expr = "the people are read back")]
async fn read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<(String, String, String, String)> =
        sqlx::query_as("select website, person, name, folded_name from people_by_website")
            .fetch_all(&standing.database.pool())
            .await
            .expect("read back");
    world.people.kept = rows
        .into_iter()
        .map(|(website, person, name, found_by)| PersonKept {
            website,
            person,
            name,
            found_by,
        })
        .collect();
}

impl HeldTournaments {
    /// The person `person` of `website`, as the people were last read back, or nothing where they
    /// are not kept.
    fn person_kept(&self, person: &str, website: &str) -> Option<&PersonKept> {
        self.people
            .kept
            .iter()
            .find(|kept| kept.person == person && kept.website == website)
    }
}

/// Checks the person `person` of `website` is shown as `name`.
///
/// # Panics
///
/// Where they were not read back, or are shown by another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the person {string} of {string} is shown as {string}")]
fn shown_as(world: &mut HeldTournaments, person: String, website: String, name: String) {
    let kept = world.person_kept(&person, &website);
    assert_eq!(
        kept.map(|kept| kept.name.as_str()),
        Some(name.as_str()),
        "{:?}",
        world.people.kept
    );
}

/// Checks the person `person` of `website` is found by `folded`.
///
/// # Panics
///
/// Where they were not read back, or are found by something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the person {string} of {string} is found by {string}")]
fn found_by(world: &mut HeldTournaments, person: String, website: String, folded: String) {
    let kept = world.person_kept(&person, &website);
    assert_eq!(
        kept.map(|kept| kept.found_by.as_str()),
        Some(folded.as_str()),
        "{:?}",
        world.people.kept
    );
}

/// Checks the person `person` of `website` is not kept.
///
/// # Panics
///
/// Where they were read back.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the person {string} of {string} is not kept")]
fn not_kept(world: &mut HeldTournaments, person: String, website: String) {
    assert!(
        world.person_kept(&person, &website).is_none(),
        "{:?}",
        world.people.kept
    );
}

/// Checks `count` people of `website` were read back.
///
/// # Panics
///
/// Where another number of them was.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^(\d+) (?:person is|people are) kept of "([^"]*)"$"#)]
fn so_many_kept(world: &mut HeldTournaments, count: usize, website: String) {
    let kept = world
        .people
        .kept
        .iter()
        .filter(|kept| kept.website == website)
        .count();
    assert_eq!(kept, count, "{:?}", world.people.kept);
}

// Written straight into the table, as a row a fault left there would be.
/// Keeps a person that no event says.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the row.
#[given(expr = "a person is kept that no event says")]
async fn a_person_no_event_says(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    sqlx::query(
        "insert into people_by_website (website, person, name, folded_name)
         values ($1, 'nobody-said', 'Nobody Said', 'nobody said')",
    )
    .bind(WEBSITE)
    .execute(&standing.database.pool())
    .await
    .expect("kept");
}

// Two changes at the same moment ------------------------------------------------------------------

/// Where a change is left open.
#[derive(Debug, Clone, Copy)]
enum LeftOpen {
    /// Its tournament is changed, and it may have others to change.
    WithMoreToDo,
    /// Everything is done, what is left to the end too, but for its transaction being kept.
    DoneButForKeeping,
}

/// What a change does last of all, after the people are worked out: says it is made, and waits to be
/// told to finish.
#[derive(Debug)]
struct WaitsToFinish(Mutex<Option<(oneshot::Sender<()>, oneshot::Receiver<()>)>>);

impl WaitsToFinish {
    /// Says the change is made, and waits until it is told to finish.
    ///
    /// # Panics
    ///
    /// Where it is waited for twice.
    async fn wait(&self) {
        let (made, told_to_finish) = self
            .0
            .lock()
            .expect("what it waits for")
            .take()
            .expect("waited for once");
        let _ = made.send(());
        // Finished too where the scenario is over and nobody is left to say so.
        let _ = told_to_finish.await;
    }
}

#[async_trait]
impl AtTheEnd for WaitsToFinish {
    async fn carry_out(&self, _left: BTreeSet<String>) -> Result<(), Failure> {
        self.wait().await;
        Ok(())
    }
}

/// Begins adding the player `called` to `tournament`, and leaves the change made and its
/// transaction open.
///
/// # Panics
///
/// As `being_added` does; or where the change comes to wait for another, since there is none.
#[given(expr = "the player {string} is being added to {string}")]
async fn is_being_added(world: &mut HeldTournaments, called: String, tournament: String) {
    assert!(
        being_added(world, called, tournament, LeftOpen::DoneButForKeeping).await,
        "The change waits for another, and there is none."
    );
}

/// Adds the player `called` to `tournament`, and leaves the change as one that has other
/// tournaments still to change.
///
/// # Panics
///
/// As `being_added` does; or where the change comes to wait for another, since there is none.
#[given(expr = "the player {string} is added to {string} by a change with more to do")]
async fn added_with_more_to_do(world: &mut HeldTournaments, called: String, tournament: String) {
    assert!(
        being_added(world, called, tournament, LeftOpen::WithMoreToDo).await,
        "The change waits for another, and there is none."
    );
}

/// Begins adding the player `called` to `tournament` while another change is open, and leaves it
/// either made with its transaction open or waiting for the other.
///
/// # Panics
///
/// As `being_added` does.
#[given(expr = "the player {string} is being added to {string} at the same moment")]
async fn is_being_added_too(world: &mut HeldTournaments, called: String, tournament: String) {
    being_added(world, called, tournament, LeftOpen::DoneButForKeeping).await;
}

/// Checks the change to `tournament` was made without waiting for another.
///
/// # Panics
///
/// Where no change to `tournament` is open, or it came to wait.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the change to {string} did not wait for another")]
fn did_not_wait(world: &mut HeldTournaments, tournament: String) {
    let changing = world
        .people
        .changing
        .iter()
        .find(|changing| changing.tournament == tournament)
        .unwrap_or_else(|| panic!("No change to {tournament} is open."));
    assert!(!changing.waited, "It waited for another change.");
}

/// Adds the player `called` to `tournament` in a transaction that is left open, where `left_open`
/// says, until the change is finished, and answers once the change is made, as true, or is waiting for a lock another
/// transaction holds, as false.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, the database cannot be reached, the
/// read models do not take the event, or the change does neither in `LONG_ENOUGH`.
async fn being_added(
    world: &mut HeldTournaments,
    called: String,
    tournament: String,
    left_open: LeftOpen,
) -> bool {
    let event = Event::from_stored(
        "tournament-player-added",
        &json!({
            "createdBy": MANAGER,
            "occurredAt": AT,
            "playerId": TournamentPlayerId::mint().value(),
            "name": called,
            "slug": called.to_lowercase().replace(' ', "-"),
            "order": 1,
        }),
    )
    .expect("an event");
    let (_, id, events) = world
        .made
        .iter_mut()
        .find(|(made, _, _)| *made == tournament)
        .unwrap_or_else(|| panic!("No tournament called {tournament} was created."));
    events.push(event.clone());
    let stream = id.value().to_owned();
    let first = u64::try_from(events.len()).expect("a count");

    let standing = world.standing().await;
    let unit_of_work = Arc::clone(&standing.unit_of_work);
    let (tournaments, contents, search) = (
        Arc::clone(&standing.read_model),
        Arc::clone(&standing.contents),
        Arc::clone(&standing.search),
    );
    // A connection of its own, since the two changes hold all the pool has.
    let mut watching = standing.database.connect().await;
    let (finish, told_to_finish) = oneshot::channel::<()>();
    let (made, is_made) = oneshot::channel::<()>();
    let waits = Arc::new(WaitsToFinish(Mutex::new(Some((made, told_to_finish)))));
    let change = tokio::spawn(async move {
        unit_of_work
            .in_transaction(|| async {
                let events = [event];
                tournaments.project(&stream, first, &events).await?;
                contents.project(&stream, first, &events).await?;
                search.project(&stream, first, &events).await?;
                match left_open {
                    LeftOpen::WithMoreToDo => waits.wait().await,
                    // Left after the people were, and so done after they are worked out.
                    LeftOpen::DoneButForKeeping => {
                        let waits: Arc<dyn AtTheEnd> = Arc::clone(&waits) as _;
                        unit_of_work.leave_to_the_end(&waits, [])?;
                    }
                }
                Ok(())
            })
            .await
            .map_err(|failure| failure.to_string())
    });
    let waited = !made_or_waiting(is_made, &mut watching).await;
    world.people.changing.push(Changing {
        tournament,
        waited,
        finish,
        change,
    });
    !waited
}

/// Answers once a change is made, which `is_made` is told, as true, or something in the database
/// `watching` is connected to is waiting for a lock, as false.
///
/// # Panics
///
/// Where the change fails first, the database cannot be asked, or the change does neither in
/// `LONG_ENOUGH`.
async fn made_or_waiting(mut is_made: oneshot::Receiver<()>, watching: &mut PgConnection) -> bool {
    tokio::time::timeout(LONG_ENOUGH, async {
        loop {
            match is_made.try_recv() {
                Ok(()) => return true,
                Err(oneshot::error::TryRecvError::Closed) => {
                    panic!("The change failed before it was made.")
                }
                Err(oneshot::error::TryRecvError::Empty) => {}
            }
            let waiting: bool = sqlx::query_scalar(
                "select exists (select 1 from pg_stat_activity
                                 where datname = current_database()
                                   and wait_event_type = 'Lock')",
            )
            .fetch_one(&mut *watching)
            .await
            .expect("asked");
            if waiting {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("The change was neither made nor waiting.")
}

/// Finishes the change to `tournament`, and waits until its transaction is kept.
///
/// # Panics
///
/// Where no change to `tournament` is open, it fails, or it is not kept in `LONG_ENOUGH`.
#[when(expr = "the change to {string} is finished")]
async fn is_finished(world: &mut HeldTournaments, tournament: String) {
    let at = world
        .people
        .changing
        .iter()
        .position(|changing| changing.tournament == tournament)
        .unwrap_or_else(|| panic!("No change to {tournament} is open."));
    let changing = world.people.changing.remove(at);
    let _ = changing.finish.send(());
    tokio::time::timeout(LONG_ENOUGH, changing.change)
        .await
        .expect("The change was not kept.")
        .expect("ran")
        .expect("kept");
}

// What is read ------------------------------------------------------------------------------------

/// How much of each table of the site's the connection has read, asked of Postgres, which counts it:
/// the times each was looked in, and the rows taken from it. What the transactions before this one
/// read may be counted in it too, since Postgres hands those on only every so often, so what one
/// asking read is what was counted after it less what was before (`read_since`).
///
/// # Panics
///
/// Where no transaction is underway, or Postgres cannot be asked.
pub async fn read_so_far(unit_of_work: &UnitOfWork) -> Vec<TableRead> {
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "select relname::text,
                coalesce(seq_scan, 0) + coalesce(idx_scan, 0),
                coalesce(seq_tup_read, 0) + coalesce(idx_tup_fetch, 0)
           from pg_stat_xact_user_tables",
    )
    .fetch_all(unit_of_work.connection().expect("a connection").get())
    .await
    .expect("asked");
    rows.into_iter()
        .map(|(table, times, rows)| TableRead { table, times, rows })
        .collect()
}

/// How much of each table has been read since `before` was counted.
///
/// # Panics
///
/// As `read_so_far` does.
pub async fn read_since(unit_of_work: &UnitOfWork, before: &[TableRead]) -> Vec<TableRead> {
    read_so_far(unit_of_work)
        .await
        .into_iter()
        .map(|mut now| {
            if let Some(then) = before.iter().find(|then| then.table == now.table) {
                now.times -= then.times;
                now.rows -= then.rows;
            }
            now
        })
        .collect()
}

/// Postgres kept from sharing a reading among workers in the transaction underway, since what a
/// worker reads is not counted in the transaction's own counts.
///
/// # Panics
///
/// Where no transaction is underway, or Postgres refuses.
pub async fn with_no_workers(unit_of_work: &UnitOfWork) {
    sqlx::query("set local max_parallel_workers_per_gather = 0")
        .execute(unit_of_work.connection().expect("a connection").get())
        .await
        .expect("set");
}

/// Searches the players of `website` for the one word `typed`, and keeps who was found and what was
/// read to find them.
///
/// # Panics
///
/// Where `website` is not one, the scenario's database cannot be made, or the search fails.
#[when(expr = "the players of {string} are searched for {string}")]
async fn searched_for(world: &mut HeldTournaments, website: String, typed: String) {
    let website = Website::from_str(&website).expect("a website");
    let standing = world.standing().await;
    let (unit_of_work, search) = (&standing.unit_of_work, &standing.search);
    let (found, read) = unit_of_work
        .in_read_only_transaction(|| async {
            with_no_workers(unit_of_work).await;
            let before = read_so_far(unit_of_work).await;
            let found = search.players(website, &[typed], 100).await?;
            Ok((found, read_since(unit_of_work, &before).await))
        })
        .await
        .expect("searched");
    world.people.found = found.found.into_iter().map(|player| player.name).collect();
    world.people.read = read;
}

/// Checks the player `name` was found by the last search.
///
/// # Panics
///
/// Where they were not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is found")]
fn is_found(world: &mut HeldTournaments, name: String) {
    assert!(
        world.people.found.contains(&name),
        "{:?}",
        world.people.found
    );
}

/// Checks the table of what `kind` names was not looked in.
///
/// # Panics
///
/// Where nothing was asked that counts what it read, or the table was looked in.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^no (player of a tournament|player of a team|tournament) is read to answer it$")]
fn none_read(world: &mut HeldTournaments, kind: String) {
    let table = match kind.as_str() {
        "player of a tournament" => "tournament_players",
        "player of a team" => "tournament_team_players",
        _ => "tournaments",
    };
    assert_eq!(
        world.table_read(table).times,
        0,
        "{:?}",
        world.tables_read()
    );
}

impl HeldTournaments {
    /// How much of `table` the last thing asked read.
    ///
    /// # Panics
    ///
    /// Where nothing was asked that counts what it read, or there is no such table, which would
    /// otherwise read as nothing having been read of it.
    pub fn table_read(&self, table: &str) -> &TableRead {
        self.people
            .read
            .iter()
            .find(|read| read.table == table)
            .unwrap_or_else(|| panic!("Nothing says what was read of {table}."))
    }

    /// Each table the last thing asked looked in at all.
    pub fn tables_read(&self) -> Vec<&TableRead> {
        self.people
            .read
            .iter()
            .filter(|read| read.times > 0)
            .collect()
    }
}

/// Keeps `count` other players, or players of one other team, in `tournament`, each a person of
/// their own, written straight into the tables, since making as many by events takes far longer and
/// how they came to be there is not what the scenario is about. Postgres is then told how big the
/// tables are, as it comes to be told of the site's.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the database does not take the rows.
#[given(regex = r#"^(\d+) other (players|team players) are kept in "([^"]*)"$"#)]
async fn others_kept(world: &mut HeldTournaments, count: i32, kind: String, tournament: String) {
    let id = world
        .made
        .iter()
        .find(|(made, _, _)| *made == tournament)
        .map_or_else(
            || panic!("No tournament called {tournament} was created."),
            |(_, id, _)| id.value().to_owned(),
        );
    let of_a_team = kind == "team players";
    let pool = world.standing().await.database.pool();
    let written = if of_a_team {
        sqlx::query(
            "insert into tournament_teams (team_id, tournament_id, name, short_name, position)
             values ('team/others', $1, 'Others', 'OTH', 1)",
        )
        .bind(&id)
        .execute(&pool)
        .await
        .expect("a team");
        sqlx::query(
            "insert into tournament_team_players
               (player_id, team_id, name, world_ranking_name, position, slug)
             select 'team-player/other-' || n, 'team/others', 'Other ' || n, 'Other ' || n, n,
                    'other-' || n
               from generate_series(1, $1) n",
        )
        .bind(count)
    } else {
        sqlx::query(
            "insert into tournament_players
               (player_id, tournament_id, name, world_ranking_name, slug)
             select 'tournament-player/other-' || n, $2, 'Other ' || n, 'Other ' || n, 'other-' || n
               from generate_series(1, $1) n",
        )
        .bind(count)
        .bind(&id)
    };
    written.execute(&pool).await.expect("the players");
    sqlx::query(
        "insert into search_by_website_players (player_id, folded_name, person, changed_at)
         select $2 || '/other-' || n, 'other ' || n, $2 || '-other-' || n, now()
           from generate_series(1, $1) n",
    )
    .bind(count)
    .bind(if of_a_team {
        "team-player"
    } else {
        "tournament-player"
    })
    .execute(&pool)
    .await
    .expect("what a search looks in");
    sqlx::raw_sql(
        "analyze tournaments, tournament_players, tournament_teams, tournament_team_players,
                 search_by_website_players",
    )
    .execute(&pool)
    .await
    .expect("told");
}

/// Asks `search`, over `unit_of_work`, for the page of the person `person`: the tournaments it has,
/// and what was read to answer it.
///
/// # Panics
///
/// Where the page cannot be read, or there is none.
async fn page_asked_for(
    unit_of_work: &UnitOfWork,
    search: &SearchByWebsite,
    person: &str,
) -> (Vec<String>, Vec<TableRead>) {
    let website = Website::from_str(WEBSITE).expect("a website");
    let (found, read) = unit_of_work
        .in_read_only_transaction(|| async {
            with_no_workers(unit_of_work).await;
            let before = read_so_far(unit_of_work).await;
            let found = search.player(website, person).await?;
            Ok((found, read_since(unit_of_work, &before).await))
        })
        .await
        .expect("asked");
    let tournaments = found
        .unwrap_or_else(|| panic!("There is no page of {person}."))
        .tournaments
        .into_iter()
        .map(|tournament| tournament.name)
        .collect();
    (tournaments, read)
}

/// Asks for the page of the person `person`.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or as `page_asked_for` does.
#[when(expr = "the page of the person {string} is asked for")]
async fn page_asked(world: &mut HeldTournaments, person: String) {
    let standing = world.standing().await;
    let (tournaments, read) =
        page_asked_for(&standing.unit_of_work, &standing.search, &person).await;
    (world.people.page, world.people.read) = (tournaments, read);
}

/// Asks for the page of the person `person` `times` times, on a connection that is then kept for
/// the scenario to ask on again.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or as `page_asked_for` does.
#[given(expr = "the page of the person {string} has been asked for {int} times on one connection")]
async fn page_asked_many_times(world: &mut HeldTournaments, person: String, times: u32) {
    let url = world.standing().await.database.url();
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .expect("a connection");
    let unit_of_work = Arc::new(UnitOfWork::new(pool));
    let search = Arc::new(SearchByWebsite::new(Arc::clone(&unit_of_work)));
    for _ in 0..times {
        page_asked_for(&unit_of_work, &search, &person).await;
    }
    world.people.on_one_connection = Some((unit_of_work, search));
}

/// Asks for the page of the person `person` on the connection it was asked for on before.
///
/// # Panics
///
/// Where it was not asked for on one before, or as `page_asked_for` does.
#[when(expr = "the page of the person {string} is asked for on that connection")]
async fn page_asked_again(world: &mut HeldTournaments, person: String) {
    let (unit_of_work, search) = world
        .people
        .on_one_connection
        .clone()
        .expect("a connection it was asked for on");
    let (tournaments, read) = page_asked_for(&unit_of_work, &search, &person).await;
    (world.people.page, world.people.read) = (tournaments, read);
}

/// Checks no more than `most` rows were read of every table there is a row to a player in.
///
/// # Panics
///
/// Where nothing was asked that counts what it read, or more were.
#[then(expr = "no more than {int} players are read to answer it")]
fn few_players_read(world: &mut HeldTournaments, most: i64) {
    let rows: i64 = [
        "tournament_players",
        "tournament_team_players",
        "search_by_website_players",
    ]
    .iter()
    .map(|table| world.table_read(table).rows)
    .sum();
    assert!(rows <= most, "{rows} were read: {:?}", world.tables_read());
}

/// Checks the page last asked for has the tournament `name`.
///
/// # Panics
///
/// Where it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page has the tournament {string}")]
fn page_has(world: &mut HeldTournaments, name: String) {
    assert!(world.people.page.contains(&name), "{:?}", world.people.page);
}

// The migration -----------------------------------------------------------------------------------

/// Takes the table of the people away, as the database was before the migration that makes it.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the change.
#[given(expr = "nothing is kept of the people")]
async fn nothing_kept(world: &mut HeldTournaments) {
    sqlx::query("drop table people_by_website")
        .execute(&world.standing().await.database.pool())
        .await
        .expect("taken away");
}

/// Applies the migration that keeps the people, alone, as `HeldTournaments::migration_applied`
/// says.
///
/// # Panics
///
/// As `HeldTournaments::migration_applied` does.
#[when(expr = "the migration that keeps the people is run")]
async fn migration_run(world: &mut HeldTournaments) {
    world.migration_applied("-people-by-website.sql").await;
}
