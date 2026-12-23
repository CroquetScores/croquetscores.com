//! The world of the tournaments by their addresses, and its steps: tournaments' events made as a
//! feature names them, projected into the read model on a database of the scenario's own, each
//! append in a request of its own, as the projecting store makes one; and what it answers and keeps
//! read back. Included by the steps of the read model's feature.
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentAddresses as _;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use cucumber::{World, given, then, when};
use serde_json::json;

use crate::database::ScenarioDatabase;

/// The read model, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<TournamentsByAddress>,
}

/// A tournament the scenario made, and every event it has recorded, in order.
#[derive(Debug)]
struct Made {
    id: TournamentId,
    events: Vec<Event>,
}

#[derive(Default, World)]
pub struct Addresses {
    pub standing: Option<Standing>,
    /// The moment the next event says it happened at.
    now: Option<String>,
    /// Every tournament made, in the order it was made: "it" is the last.
    made: Vec<Made>,
    /// Where the scenario said so, the events that follow, held to be projected together.
    held: Option<Vec<Event>>,
    /// What the last projection came to.
    projected: Option<Result<(), String>>,
    /// What the last looking for answered.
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

/// The start of a tournament found at `address`, in the year the address is in, as a tournament's
/// always is.
///
/// # Panics
///
/// Where `address` is shorter than the four characters of a year, or its fourth is not the end of a
/// character.
fn start_of(address: &str) -> String {
    format!("{}-10-03T00:00:00.000Z", &address[..4])
}

impl Addresses {
    /// The read model and the scenario's database it is kept in, stood up the first time they are
    /// asked for.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::create` does: where the database cannot be reached, or the template it
    /// is copied from cannot be made.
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

    /// The moment the scenario has said it is.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment.
    fn moment(&self) -> String {
        self.now.clone().expect("The scenario has said no moment.")
    }

    /// The tournament made last.
    ///
    /// # Panics
    ///
    /// Where no tournament has been made.
    fn it(&mut self) -> &mut Made {
        self.made.last_mut().expect("No tournament has been made.")
    }

    /// An event of `name` as a tournament keeps one, at the scenario's moment.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment, `more` is not an object, or an event of `name` cannot
    /// be read from what it says, which is a fault in the steps. Otherwise never in practice: only
    /// where `Event::from_stored` does, and it says why it does not.
    fn event(&self, name: &str, more: &serde_json::Value) -> Event {
        let mut data = json!({
            "createdBy": "account/00000000-0000-4000-8000-000000000001",
            "occurredAt": self.moment(),
        });
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        Event::from_stored(name, &data).expect("an event")
    }

    /// An event of `name` that places a tournament at `address`, as creating or moving one does.
    ///
    /// # Panics
    ///
    /// Where `address` does not begin with a year and go on to a sport, as `start_of` says, or
    /// where `event` does: the scenario has said no moment, or an event of `name` cannot be read
    /// from what it says.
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
        self.event(name, &more)
    }

    /// Projects `events` of the tournament `at`, in a request of its own, as an append would,
    /// unless the scenario is holding the events that follow to project them together.
    ///
    /// # Panics
    ///
    /// Where no tournament was made at `at`, or the read model cannot be stood up, as `standing`
    /// says.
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

    /// Projects `events` of `stream`, the first of them being event `first`, in a request of its
    /// own, and keeps what came of it.
    ///
    /// # Panics
    ///
    /// As `standing` does: where the database cannot be reached.
    async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let outcome = standing
            .unit_of_work
            .in_transaction(|| async { read_model.project(&stream, first, &events).await })
            .await;
        self.projected = Some(outcome.map_err(|failure| failure.to_string()));
    }

    /// Creates a tournament at `address`, at the scenario's moment.
    ///
    /// # Panics
    ///
    /// As `placed` and `record` do: where `address` is not a year, a sport and a name, the scenario
    /// has said no moment, or the database cannot be reached.
    async fn create(&mut self, address: &str) {
        let created = self.placed("tournament-created", address);
        self.made.push(Made {
            id: TournamentId::mint(),
            events: Vec::new(),
        });
        let at = self.made.len() - 1;
        self.record(at, vec![created]).await;
    }

    /// Looks for the addresses taken in the year and sport `written`, by `by`, or by a tournament
    /// that has none where it is nothing.
    ///
    /// # Panics
    ///
    /// Where `written` is not a year and a sport, the database cannot be reached, or the read model
    /// fails to look.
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

    /// The year the tournament made last is in, the year it was in before, and when it changed, as
    /// the database keeps them.
    ///
    /// # Panics
    ///
    /// Where no tournament has been made, the database cannot be reached, it keeps no years for the
    /// tournament, or the moment kept is not one a moment can be.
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

    /// When the tournament at `address` came to be held there, as the database keeps it.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, no tournament is kept at `address`, or the moment kept
    /// is not one a moment can be.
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

    /// What the database says the time is.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, or its time is not one a moment can be.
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

/// Creates a tournament at `address`, projecting the event that says so.
///
/// # Panics
///
/// Where `address` is not a year, a sport and a name, the scenario has said no moment, or the
/// read model cannot be stood up, as `Addresses::create` says.
#[given(expr = "a tournament is created at {string}")]
#[given(expr = "another tournament is created at {string}")]
#[when(expr = "another tournament is created at {string}")]
async fn created(world: &mut Addresses, address: String) {
    world.create(&address).await;
}

/// Moves the tournament made last to `address`, projecting the event that says so.
///
/// # Panics
///
/// Where no tournament has been made, `address` is not a year, a sport and a name, the scenario
/// has said no moment, or the read model cannot be stood up.
#[given(expr = "it is moved to {string}")]
#[when(expr = "it is moved to {string}")]
async fn moved(world: &mut Addresses, address: String) {
    let updated = world.placed("tournament-updated", &address);
    let at = world.made.len() - 1;
    world.record(at, vec![updated]).await;
}

/// Archives the tournament made last, projecting the event that says so.
///
/// # Panics
///
/// Where no tournament has been made, the scenario has said no moment, or the read model cannot be
/// stood up. Where `Addresses::event` does, as it says.
#[given(expr = "it is archived")]
async fn archived(world: &mut Addresses) {
    let archived = world.event("tournament-archived", &json!({}));
    let at = world.made.len() - 1;
    world.record(at, vec![archived]).await;
}

// Written straight into the read model, as nothing on the site writes it, for a row the events
// never said.
/// Puts a row for `address` straight into the read model.
///
/// # Panics
///
/// Where the read model cannot be stood up, or the database does not take the row.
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

/// Projects the events held, together, of the last tournament made, which is the only one whose
/// events a scenario holds.
///
/// # Panics
///
/// Where no events are held, no tournament has been made, or the read model cannot be stood up.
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

/// Projects every event of the tournament made last again, from its first.
///
/// # Panics
///
/// Where no tournament has been made, or the read model cannot be stood up.
#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut Addresses) {
    let it = world.it();
    let (stream, events) = (it.id.value().to_owned(), it.events.clone());
    world.project(stream, 0, events).await;
}

/// Clears the read model and makes it again from the events of every tournament made.
///
/// # Panics
///
/// Where the read model cannot be stood up, or clearing or rebuilding it fails.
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
        .in_transaction(|| {
            // Its writes kept back and sent together, as a rebuild of the read models keeps
            // them (`read_models/rebuild.feature`).
            standing.unit_of_work.batching_writes(|| async {
                read_model.clear().await?;
                for (stream, events) in &made {
                    read_model.rebuild_from_stream(stream, events).await?;
                }
                Ok(())
            })
        })
        .await
        .expect("made again");
}

// What it answers -------------------------------------------------------------------------------

/// Looks for the addresses taken in the year and sport `written`, by a tournament that has none.
///
/// # Panics
///
/// Where `written` is not a year and a sport, the read model cannot be stood up, or it fails to
/// look, as `Addresses::look_for` says.
#[when(expr = "the addresses taken in {string} are looked for")]
async fn looked_for(world: &mut Addresses, written: String) {
    world.look_for(&written, None).await;
}

/// Looks for the addresses taken in the year and sport `written`, by the tournament made last.
///
/// # Panics
///
/// Where no tournament has been made, or as `Addresses::look_for` does: `written` is not a year
/// and a sport, the read model cannot be stood up, or it fails to look.
#[when(expr = "the addresses taken in {string} are looked for by it")]
async fn looked_for_by_it(world: &mut Addresses, written: String) {
    let it = world.it().id.clone();
    world.look_for(&written, Some(it)).await;
}

/// Looks for the addresses taken in the year and sport `written`, by the first tournament made.
///
/// # Panics
///
/// Where no tournament has been made, or as `Addresses::look_for` does: `written` is not a year
/// and a sport, the read model cannot be stood up, or it fails to look.
#[when(expr = "the addresses taken in {string} are looked for by the first tournament")]
async fn looked_for_by_the_first(world: &mut Addresses, written: String) {
    let first = world.made.first().expect("a tournament").id.clone();
    world.look_for(&written, Some(first)).await;
}

/// The addresses found taken.
///
/// # Panics
///
/// Where nothing has been looked for yet.
fn the_taken(world: &Addresses) -> &HashSet<String> {
    world.taken.as_ref().expect("Nothing has been looked for.")
}

/// Checks `address` is among the addresses found taken.
///
/// # Panics
///
/// Where nothing has been looked for, or `address` is not among what was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among them")]
fn among_them(world: &mut Addresses, address: String) {
    assert!(the_taken(world).contains(&address), "{:?}", world.taken);
}

/// Checks `address` is not among the addresses found taken.
///
/// # Panics
///
/// Where nothing has been looked for, or `address` is among what was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not among them")]
fn not_among_them(world: &mut Addresses, address: String) {
    assert!(!the_taken(world).contains(&address), "{:?}", world.taken);
}

/// Checks the last projection failed.
///
/// # Panics
///
/// Where nothing has been projected, or the last projection did not fail.
#[then(expr = "projecting it fails")]
fn projecting_fails(world: &mut Addresses) {
    assert!(
        matches!(world.projected, Some(Err(_))),
        "{:?}",
        world.projected
    );
}

/// Checks the last projection did not fail.
///
/// # Panics
///
/// Where nothing has been projected, or the last projection failed.
#[then(expr = "projecting it does not fail")]
fn projecting_does_not_fail(world: &mut Addresses) {
    assert_eq!(world.projected, Some(Ok(())));
}

// What it keeps ----------------------------------------------------------------------------------

/// Checks the tournament at `address` has been held there since `moment`.
///
/// # Panics
///
/// Where no tournament is kept at `address`, it has been held there since another moment, or the
/// read model cannot be stood up, as `Addresses::held_since` says.
#[then(expr = "{string} has been held since {string}")]
async fn held_since(world: &mut Addresses, address: String, moment: String) {
    assert_eq!(world.held_since(&address).await.to_iso_string(), moment);
}

/// Checks the tournament at `address` has been held there since no later than the database's
/// now.
///
/// # Panics
///
/// Where no tournament is kept at `address`, it has been held there since later than now, or the
/// read model cannot be stood up.
#[then(expr = "{string} has been held since no later than now")]
async fn held_since_no_later_than_now(world: &mut Addresses, address: String) {
    let since = world.held_since(&address).await;
    let now = world.now_in_the_database().await;
    assert!(since.to_millis() <= now.to_millis(), "{since:?}");
}

/// Checks the tournament made last is in `year`.
///
/// # Panics
///
/// Where it is in another year, or as `Addresses::years` does: no tournament has been made, or the
/// database keeps no years for it.
#[then(expr = "it is in the year {int}")]
async fn in_the_year(world: &mut Addresses, year: i32) {
    assert_eq!(world.years().await.0, year);
}

/// Checks the tournament made last was in `year` before.
///
/// # Panics
///
/// Where it was in another year or in none, or as `Addresses::years` does: no tournament has been
/// made, or the database keeps no years for it.
#[then(expr = "it was in the year {int} before")]
async fn was_in_the_year(world: &mut Addresses, year: i32) {
    assert_eq!(world.years().await.1, Some(year));
}

/// Checks the tournament made last was in no year before.
///
/// # Panics
///
/// Where it was in a year before, or as `Addresses::years` does: no tournament has been made, or
/// the database keeps no years for it.
#[then(expr = "it was in no year before")]
async fn was_in_no_year(world: &mut Addresses) {
    assert_eq!(world.years().await.1, None);
}

/// Checks the tournament made last came into its year at `moment`.
///
/// # Panics
///
/// Where it came into its year at another moment, or as `Addresses::years` does: no tournament has
/// been made, or the database keeps no years for it.
#[then(expr = "it came into its year at {string}")]
async fn came_into_its_year(world: &mut Addresses, moment: String) {
    assert_eq!(world.years().await.2.to_iso_string(), moment);
}

/// Checks the tournament made last came into its year no later than the database's now.
///
/// # Panics
///
/// Where it came into its year later than now, or as `Addresses::years` does: no tournament has
/// been made, or the database keeps no years for it.
#[then(expr = "it came into its year no later than now")]
async fn came_into_its_year_no_later_than_now(world: &mut Addresses) {
    let at = world.years().await.2;
    let now = world.now_in_the_database().await;
    assert!(at.to_millis() <= now.to_millis(), "{at:?}");
}
