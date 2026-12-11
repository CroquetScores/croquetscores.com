// The world of the tournaments by their addresses, and its steps: tournaments' events made as a
// feature names them, projected into the read model on a database of the scenario's own, each
// append in a request of its own, as the projecting store makes one; and what it answers and keeps
// read back. Included by the steps of the read model's feature.
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_operations::TournamentAddresses as _;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_infrastructure::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::json;

use crate::database::ScenarioDatabase;

// The read model, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<TournamentsByAddress>,
}

// A tournament the scenario made, and every event it has recorded, in order.
#[derive(Debug)]
struct Made {
    id: TournamentId,
    events: Vec<Event>,
}

#[derive(Default, World)]
pub struct Addresses {
    pub standing: Option<Standing>,
    // The moment the next event says it happened at.
    now: Option<String>,
    // Every tournament made, in the order it was made: "it" is the last.
    made: Vec<Made>,
    // Where the scenario said so, the events that follow, held to be projected together.
    held: Option<Vec<Event>>,
    // What the last projection came to, and what the last looking for answered.
    projected: Option<Result<(), String>>,
    taken: Option<HashSet<String>>,
}

impl std::fmt::Debug for Addresses {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Addresses")
            .field("made", &self.made)
            .field("projected", &self.projected)
            .finish_non_exhaustive()
    }
}

// The start of a tournament found at `address`, in the year the address is in, as a tournament's
// always is.
fn start_of(address: &str) -> String {
    format!("{}-10-03T00:00:00.000Z", &address[..4])
}

impl Addresses {
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            let read_model = Arc::new(TournamentsByAddress::new(Arc::clone(&unit_of_work)));
            self.standing = Some(Standing {
                database,
                unit_of_work,
                read_model,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    fn moment(&self) -> String {
        self.now.clone().expect("The scenario has said no moment.")
    }

    fn it(&mut self) -> &mut Made {
        self.made.last_mut().expect("No tournament has been made.")
    }

    // An event of `name` as a tournament keeps one, at the scenario's moment.
    fn event(&self, name: &str, more: serde_json::Value) -> Event {
        let mut data = json!({
            "createdBy": "account/00000000-0000-4000-8000-000000000001",
            "occurredAt": self.moment(),
        });
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        Event::from_stored(name, &data).expect("an event")
    }

    fn placed(&self, name: &str, address: &str) -> Event {
        let mut more = json!({
            "name": "Spring Open",
            "starts": start_of(address),
            "finishes": start_of(address),
            "format": "Standard",
            "sport": address.split('/').nth(1).expect("a sport"),
            "country": "au",
            "national": false,
            "international": false,
            "address": address,
        });
        if name == "tournament-created" {
            more["website"] = json!("croquetscores.com");
        }
        self.event(name, more)
    }

    // Projects `events` of the tournament `at`, in a request of its own, as an append would, unless
    // the scenario is holding the events that follow to project them together.
    async fn record(&mut self, at: usize, events: Vec<Event>) {
        let first = self.made[at].events.len();
        self.made[at].events.extend(events.iter().cloned());
        if let Some(held) = self.held.as_mut() {
            held.extend(events);
            return;
        }
        let stream = self.made[at].id.value().to_owned();
        self.project(stream, u64::try_from(first).expect("a count"), events)
            .await;
    }

    async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let outcome = standing
            .unit_of_work
            .in_transaction(|| async { read_model.project(&stream, first, &events).await })
            .await;
        self.projected = Some(outcome.map_err(|failure| failure.to_string()));
    }

    async fn create(&mut self, address: &str) {
        let created = self.placed("tournament-created", address);
        self.made.push(Made {
            id: TournamentId::mint(),
            events: Vec::new(),
        });
        let at = self.made.len() - 1;
        self.record(at, vec![created]).await;
    }

    async fn look_for(&mut self, written: &str, by: Option<TournamentId>) {
        let (year, sport) = written.split_once('/').expect("a year and a sport");
        let year: i64 = year.parse().expect("a year");
        // Where the scenario names no tournament, by one that has none.
        let by = by.unwrap_or_else(TournamentId::mint);
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let sport = Sport::from_str(sport).expect("a sport");
        let taken = standing
            .unit_of_work
            .in_transaction(|| async { read_model.taken_in(year, sport, &by).await })
            .await
            .expect("looked for");
        self.taken = Some(taken);
    }

    async fn years(&mut self) -> (i32, Option<i32>, ReadOnlyDate) {
        let stream = self.it().id.value().to_owned();
        let standing = self.standing().await;
        let (year, previous, millis): (i32, Option<i32>, i64) = sqlx::query_as(
            "select year, previous_year, round(extract(epoch from changed_at) * 1000)::bigint
               from tournament_years where tournament_id = $1",
        )
        .bind(stream)
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("its years");
        let at = ReadOnlyDate::from_millis(millis).expect("a moment");
        (year, previous, at)
    }

    async fn held_since(&mut self, address: &str) -> ReadOnlyDate {
        let standing = self.standing().await;
        let millis: i64 = sqlx::query_scalar(
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from tournaments_by_address where address = $1",
        )
        .bind(address)
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("its moment");
        ReadOnlyDate::from_millis(millis).expect("a moment")
    }

    async fn now_in_the_database(&mut self) -> ReadOnlyDate {
        let standing = self.standing().await;
        let millis: i64 =
            sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
                .fetch_one(&mut standing.database.connect().await)
                .await
                .expect("now");
        ReadOnlyDate::from_millis(millis).expect("a moment")
    }
}

// What was done ----------------------------------------------------------------------------------

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Addresses, moment: String) {
    world.now = Some(moment);
}

#[given(expr = "a tournament is created at {string}")]
#[given(expr = "another tournament is created at {string}")]
#[when(expr = "another tournament is created at {string}")]
async fn created(world: &mut Addresses, address: String) {
    world.create(&address).await;
}

#[given(expr = "it is moved to {string}")]
#[when(expr = "it is moved to {string}")]
async fn moved(world: &mut Addresses, address: String) {
    let updated = world.placed("tournament-updated", &address);
    let at = world.made.len() - 1;
    world.record(at, vec![updated]).await;
}

#[given(expr = "it is archived")]
async fn archived(world: &mut Addresses) {
    let archived = world.event("tournament-archived", json!({}));
    let at = world.made.len() - 1;
    world.record(at, vec![archived]).await;
}

// Written straight into the read model, as nothing on the site writes it, for a row the events
// never said.
#[given(expr = "{string} is held by a tournament with no events")]
async fn held_with_no_events(world: &mut Addresses, address: String) {
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournaments_by_address (address, tournament_id, changed_at)
         values ($1, $2, now())",
    )
    .bind(address)
    .bind(TournamentId::mint().value())
    .execute(&mut standing.database.connect().await)
    .await
    .expect("held");
}

#[given(expr = "the events that follow are projected together")]
fn held_together(world: &mut Addresses) {
    world.held = Some(Vec::new());
}

// Of the last tournament made, which is the only one whose events a scenario holds.
#[when(expr = "the events held are projected")]
async fn held_projected(world: &mut Addresses) {
    let held = world.held.take().expect("No events are held.");
    let it = world.it();
    let first = it.events.len() - held.len();
    let stream = it.id.value().to_owned();
    world
        .project(stream, u64::try_from(first).expect("a count"), held)
        .await;
}

#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut Addresses) {
    let it = world.it();
    let (stream, events) = (it.id.value().to_owned(), it.events.clone());
    world.project(stream, 0, events).await;
}

#[when(expr = "the read model is made again from the events")]
async fn made_again(world: &mut Addresses) {
    let made: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .map(|made| (made.id.value().to_owned(), made.events.clone()))
        .collect();
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    standing
        .unit_of_work
        .in_transaction(|| async {
            read_model.clear().await?;
            for (stream, events) in &made {
                read_model.rebuild_from_stream(stream, events).await?;
            }
            Ok(())
        })
        .await
        .expect("made again");
}

// What it answers -------------------------------------------------------------------------------

#[when(expr = "the addresses taken in {string} are looked for")]
async fn looked_for(world: &mut Addresses, written: String) {
    world.look_for(&written, None).await;
}

#[when(expr = "the addresses taken in {string} are looked for by it")]
async fn looked_for_by_it(world: &mut Addresses, written: String) {
    let it = world.it().id.clone();
    world.look_for(&written, Some(it)).await;
}

#[when(expr = "the addresses taken in {string} are looked for by the first tournament")]
async fn looked_for_by_the_first(world: &mut Addresses, written: String) {
    let first = world.made.first().expect("a tournament").id.clone();
    world.look_for(&written, Some(first)).await;
}

fn the_taken(world: &Addresses) -> &HashSet<String> {
    world.taken.as_ref().expect("Nothing has been looked for.")
}

#[then(expr = "{string} is among them")]
fn among_them(world: &mut Addresses, address: String) {
    assert!(the_taken(world).contains(&address), "{:?}", world.taken);
}

#[then(expr = "{string} is not among them")]
fn not_among_them(world: &mut Addresses, address: String) {
    assert!(!the_taken(world).contains(&address), "{:?}", world.taken);
}

#[then(expr = "projecting it fails")]
fn projecting_fails(world: &mut Addresses) {
    assert!(
        matches!(world.projected, Some(Err(_))),
        "{:?}",
        world.projected
    );
}

#[then(expr = "projecting it does not fail")]
fn projecting_does_not_fail(world: &mut Addresses) {
    assert_eq!(world.projected, Some(Ok(())));
}

// What it keeps ----------------------------------------------------------------------------------

#[then(expr = "{string} has been held since {string}")]
async fn held_since(world: &mut Addresses, address: String, moment: String) {
    assert_eq!(world.held_since(&address).await.to_iso_string(), moment);
}

#[then(expr = "{string} has been held since no later than now")]
async fn held_since_no_later_than_now(world: &mut Addresses, address: String) {
    let since = world.held_since(&address).await;
    let now = world.now_in_the_database().await;
    assert!(since.to_millis() <= now.to_millis(), "{since:?}");
}

#[then(expr = "it is in the year {int}")]
async fn in_the_year(world: &mut Addresses, year: i32) {
    assert_eq!(world.years().await.0, year);
}

#[then(expr = "it was in the year {int} before")]
async fn was_in_the_year(world: &mut Addresses, year: i32) {
    assert_eq!(world.years().await.1, Some(year));
}

#[then(expr = "it was in no year before")]
async fn was_in_no_year(world: &mut Addresses) {
    assert_eq!(world.years().await.1, None);
}

#[then(expr = "it came into its year at {string}")]
async fn came_into_its_year(world: &mut Addresses, moment: String) {
    assert_eq!(world.years().await.2.to_iso_string(), moment);
}

#[then(expr = "it came into its year no later than now")]
async fn came_into_its_year_no_later_than_now(world: &mut Addresses) {
    let at = world.years().await.2;
    let now = world.now_in_the_database().await;
    assert!(at.to_millis() <= now.to_millis(), "{at:?}");
}
