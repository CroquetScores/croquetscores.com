//! The world of the manager notes by tournament, and its steps: notes' events made as a feature
//! names them, projected into the read model on a database of the scenario's own, each append in a
//! request of its own, as the projecting store makes one; and what it answers read back. Included
//! by the steps of the read model's feature.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::its_notes::manager_note_operations::{
    ManagerNoteHeading, ManagerNoteRead, TournamentManagerNotes as _,
};
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use cucumber::{World, given, then, when};
use serde_json::json;

use crate::database::ScenarioDatabase;

/// What the notes are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<ManagerNotesByTournament>,
}

/// Whoever writes, where nothing turns on it.
const WRITER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

#[derive(Default, World)]
pub struct ManagerNotes {
    pub standing: Option<Standing>,
    /// The moment the next event says it happened at.
    now: Option<String>,
    /// The tournaments the scenario has named, by name.
    tournaments: Vec<(String, TournamentId)>,
    /// Every note added, by the title it was added with, and its events, in the order they were
    /// kept.
    added: Vec<(String, ManagerNoteId, Vec<Event>)>,
    /// What the next adding or editing of each note, by the title it was added with, is to say.
    saying: Vec<(String, String)>,
    /// Whether the rebuild takes the notes' streams the latest added first.
    latest_first: bool,
    /// What the last looking for answered.
    found: Vec<ManagerNoteHeading>,
    taken: Option<Vec<String>>,
    /// What the last reading of one note answered, once one has been read: the note, nothing, or
    /// what it was refused with.
    read: Option<Result<Option<ManagerNoteRead>, String>>,
}

impl std::fmt::Debug for ManagerNotes {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ManagerNotes")
            .field("found", &self.found)
            .field("taken", &self.taken)
            .field("read", &self.read)
            .finish_non_exhaustive()
    }
}

impl ManagerNotes {
    /// The scenario's database, unit of work and read model, stood up the first time they are
    /// asked for.
    ///
    /// # Panics
    ///
    /// Where the database cannot be made, as `ScenarioDatabase::create` says.
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            let read_model = Arc::new(ManagerNotesByTournament::new(Arc::clone(&unit_of_work)));
            self.standing = Some(Standing {
                database,
                unit_of_work,
                read_model,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    /// The moment the scenario said it is.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment.
    fn moment(&self) -> String {
        self.now.clone().expect("The scenario has said no moment.")
    }

    /// The id of the tournament the scenario calls `name`, made the first time it is named.
    fn tournament_called(&mut self, name: &str) -> TournamentId {
        if let Some((_, id)) = self.tournaments.iter().find(|(called, _)| called == name) {
            return id.clone();
        }
        let id = TournamentId::mint();
        self.tournaments.push((name.to_owned(), id.clone()));
        id
    }

    /// Hands `events`, the first of them event `first` of `stream`, to the read model.
    ///
    /// # Panics
    ///
    /// Where the read model does not take them, or as `ManagerNotes::standing` does.
    async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        standing
            .unit_of_work
            .in_transaction(|| async { read_model.project(&stream, first, &events).await })
            .await
            .expect("projected");
    }

    /// What the note added with `title` is to say, which is nothing until the scenario says.
    fn said_by(&self, title: &str) -> String {
        self.saying
            .iter()
            .find(|(named, _)| named == title)
            .map_or_else(String::new, |(_, said)| said.clone())
    }

    /// Appends an event of `name` to the note added with `title`, at the scenario's moment, as its
    /// writer.
    ///
    /// # Panics
    ///
    /// Where no note was added called `title`, where the scenario has said no moment, where `more`
    /// is not a JSON object or not what an event of `name` says, or as `ManagerNotes::project`
    /// does. Otherwise never in practice: only where `Event::from_stored` does, and it says why it
    /// does not.
    async fn append_to(&mut self, title: &str, name: &str, more: serde_json::Value) {
        let mut data = json!({"createdBy": WRITER, "occurredAt": self.moment()});
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        let event = Event::from_stored(name, &data).expect("an event");
        let at = self
            .added
            .iter()
            .position(|(added, _, _)| added == title)
            .unwrap_or_else(|| panic!("No note was added called {title}."));
        let (_, id, events) = &mut self.added[at];
        events.push(event.clone());
        let (stream, first) = (
            id.value().to_owned(),
            u64::try_from(events.len()).expect("a count"),
        );
        self.project(stream, first, vec![event]).await;
    }

    /// Adds a note called `title` to the tournament called `name`, as `id`.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment, or as `ManagerNotes::project` does. Otherwise never
    /// in practice: only where `Event::from_stored` does, and it says why it does not.
    async fn add(&mut self, title: &str, name: &str, id: ManagerNoteId) {
        let tournament = self.tournament_called(name);
        let event = Event::from_stored(
            "manager-note-added",
            &json!({
                "createdBy": WRITER,
                "occurredAt": self.moment(),
                "tournamentId": tournament.value(),
                "title": title,
                "description": self.said_by(title),
                "slug": slug_of(title),
            }),
        )
        .expect("an event");
        self.added
            .push((title.to_owned(), id.clone(), vec![event.clone()]));
        self.project(id.value().to_owned(), 1, vec![event]).await;
    }

    /// The row kept for the note added with `title`, which `column` of the table says.
    ///
    /// # Panics
    ///
    /// Where no note was added called `title`, where no row is kept for it or `column` does not
    /// hold text, or where the database cannot be reached, as `ManagerNotes::standing` and
    /// `ScenarioDatabase::connect` say.
    async fn kept(&mut self, title: &str, column: &str) -> String {
        let id = self
            .added
            .iter()
            .find(|(added, _, _)| added == title)
            .unwrap_or_else(|| panic!("No note was added called {title}."))
            .1
            .clone();
        let standing = self.standing().await;
        // The column is one this file names, never one a scenario says.
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select {column} from manager_notes_by_tournament where note_id = $1"
        )))
        .bind(id.value())
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("a row")
    }
}

/// A stand-in for the slug a note's adding gives it, where nothing else has it: good enough for the
/// plain titles these scenarios use, and not for one with punctuation or accents, so no scenario
/// asserts on the slug of such a title. What makes the real slug is the domain's, and is specified
/// there (`domain/tournaments/manager_note/add`).
fn slug_of(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

// What was done ----------------------------------------------------------------------------------

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut ManagerNotes, moment: String) {
    world.now = Some(moment);
}

#[given(expr = "the manager note {string} is to say {string}")]
fn is_to_say(world: &mut ManagerNotes, title: String, said: String) {
    world.saying.retain(|(named, _)| *named != title);
    world.saying.push((title, said));
}

/// Adds a note called `title` to the tournament called `name`, and projects its adding.
///
/// # Panics
///
/// Where the scenario has said no moment, where the scenario's database cannot be made, or where
/// the read model does not take the event, as `ManagerNotes::add` says.
#[given(expr = "the manager note {string} is added to the tournament {string}")]
async fn added(world: &mut ManagerNotes, title: String, name: String) {
    world.add(&title, &name, ManagerNoteId::mint()).await;
}

/// Adds a note called `title` to the tournament called `name`, known by `id`, and projects its
/// adding.
///
/// # Panics
///
/// Where `id` is not a manager note's id, where the scenario has said no moment, where the
/// scenario's database cannot be made, or where the read model does not take the event, as
/// `ManagerNotes::add` says.
#[given(expr = "the manager note {string} is added to the tournament {string} as {string}")]
async fn added_as(world: &mut ManagerNotes, title: String, name: String, id: String) {
    let id = ManagerNoteId::from_str(&id).expect("a note's id");
    world.add(&title, &name, id).await;
}

/// Named by the title it was added with, as a scenario goes on naming it.
///
/// # Panics
///
/// Where no note was added called `title`, where the scenario has said no moment, where the
/// scenario's database cannot be made, or where the read model does not take the event, as
/// `ManagerNotes::append_to` says.
#[given(expr = "the manager note {string} is edited to {string}")]
async fn edited(world: &mut ManagerNotes, title: String, to: String) {
    let data = json!({"title": to, "description": world.said_by(&title)});
    world.append_to(&title, "manager-note-edited", data).await;
}

/// Deletes the note added with `title`, and projects its deleting.
///
/// # Panics
///
/// Where no note was added called `title`, where the scenario has said no moment, where the
/// scenario's database cannot be made, or where the read model does not take the event, as
/// `ManagerNotes::append_to` says.
#[given(expr = "the manager note {string} is deleted")]
async fn deleted(world: &mut ManagerNotes, title: String) {
    world
        .append_to(&title, "manager-note-deleted", json!({}))
        .await;
}

#[given(expr = "the notes' streams are to be rebuilt the latest added first")]
fn latest_first(world: &mut ManagerNotes) {
    world.latest_first = true;
}

/// Hands every note's events to the read model again, from the first.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where the read model does not take them, as
/// `ManagerNotes::project` says.
#[when(expr = "the note's events are projected again")]
async fn projected_again(world: &mut ManagerNotes) {
    for (_, id, events) in world.added.clone() {
        world.project(id.value().to_owned(), 1, events).await;
    }
}

/// Emptied, then each stream in turn, as rebuilding the read models does, in one transaction.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where rebuilding fails.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut ManagerNotes) {
    let mut streams: Vec<(ManagerNoteId, Vec<Event>)> = world
        .added
        .iter()
        .map(|(_, id, events)| (id.clone(), events.clone()))
        .collect();
    if world.latest_first {
        streams.reverse();
    }
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    standing
        .unit_of_work
        .in_transaction(|| {
            // Its writes kept back and sent together, as a rebuild of the read models keeps
            // them (`read_models/rebuild.feature`).
            standing.unit_of_work.batching_writes(|| async {
                read_model.clear().await?;
                for (id, events) in &streams {
                    read_model.rebuild_from_stream(id.value(), events).await?;
                }
                Ok(())
            })
        })
        .await
        .expect("rebuilt");
}

// What it answers -------------------------------------------------------------------------------

/// Looks for the manager notes of the tournament called `name`.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where looking for them fails.
#[when(expr = "the manager notes of {string} are looked for")]
async fn looked_for(world: &mut ManagerNotes, name: String) {
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    world.found = standing
        .unit_of_work
        .in_transaction(|| async { read_model.of(&tournament).await })
        .await
        .expect("looked for");
}

/// Looks for the slugs the notes of the tournament called `name` have taken.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where looking for them fails.
#[when(expr = "the slugs taken by the notes of {string} are looked for")]
async fn taken_looked_for(world: &mut ManagerNotes, name: String) {
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    world.taken = Some(
        standing
            .unit_of_work
            .in_transaction(|| async { read_model.slugs_taken_in(&tournament).await })
            .await
            .expect("looked for"),
    );
}

/// The first manager note found.
///
/// # Panics
///
/// Where no manager note was found.
fn first(world: &ManagerNotes) -> &ManagerNoteHeading {
    world.found.first().expect("No manager note was found.")
}

/// Checks the first manager note found is titled `title`.
///
/// # Panics
///
/// Where no manager note was found, or where the first is titled otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note found is {string}")]
fn first_found(world: &mut ManagerNotes, title: String) {
    assert_eq!(
        world.found.first().map(|found| found.title.as_str()),
        Some(title.as_str()),
        "{:?}",
        world.found
    );
}

/// Checks the second manager note found is titled `title`.
///
/// # Panics
///
/// Where fewer than two manager notes were found, or where the second is titled otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second manager note found is {string}")]
fn second_found(world: &mut ManagerNotes, title: String) {
    assert_eq!(
        world.found.get(1).map(|found| found.title.as_str()),
        Some(title.as_str()),
        "{:?}",
        world.found
    );
}

/// Checks no manager note was found.
///
/// # Panics
///
/// Where a manager note was found.
#[then(expr = "no manager notes are found")]
fn none_found(world: &mut ManagerNotes) {
    assert!(world.found.is_empty(), "{:?}", world.found);
}

/// Checks `count` manager notes were found.
///
/// # Panics
///
/// Where another number was found.
#[then(expr = "{int} manager note is found")]
fn count_found(world: &mut ManagerNotes, count: usize) {
    assert_eq!(world.found.len(), count, "{:?}", world.found);
}

/// Checks the first manager note found is known by `id`.
///
/// # Panics
///
/// Where no manager note was found, or where the first is known by another id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note found is known by {string}")]
fn first_known_by(world: &mut ManagerNotes, id: String) {
    assert_eq!(first(world).id, id);
}

/// Checks the first manager note found is found at `slug`.
///
/// # Panics
///
/// Where no manager note was found, or where the first is found at another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note found is found at {string}")]
fn first_found_at(world: &mut ManagerNotes, slug: String) {
    assert_eq!(first(world).slug, slug);
}

/// Checks the first manager note found was written at `moment`.
///
/// # Panics
///
/// Where no manager note was found, or where the first was written at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note found was written at {string}")]
fn first_written_at(world: &mut ManagerNotes, moment: String) {
    assert_eq!(first(world).written_at.to_iso_string(), moment);
}

/// Checks the first manager note found last changed at `moment`.
///
/// # Panics
///
/// Where no manager note was found, or where the first last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note found last changed at {string}")]
fn first_last_changed(world: &mut ManagerNotes, moment: String) {
    assert_eq!(first(world).changed_at.to_iso_string(), moment);
}

/// The database's own now, in milliseconds since the start of 1970.
///
/// # Panics
///
/// Where the database cannot be reached, as `ManagerNotes::standing` and
/// `ScenarioDatabase::connect` say.
async fn now_in_millis(world: &mut ManagerNotes) -> i64 {
    let standing = world.standing().await;
    sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now")
}

/// Checks the first manager note found was written no later than the database's now.
///
/// # Panics
///
/// Where no manager note was found, where the scenario's database cannot be made or reached, or
/// where the note was written later than now.
#[then(expr = "the first manager note found was written no later than now")]
async fn first_written_by_now(world: &mut ManagerNotes) {
    let at = first(world).written_at;
    let now = now_in_millis(world).await;
    assert!(at.to_millis() <= now, "{at:?}");
}

/// Checks the first manager note found last changed no later than the database's now.
///
/// # Panics
///
/// Where no manager note was found, where the scenario's database cannot be made or reached, or
/// where the note last changed later than now.
#[then(expr = "the first manager note found last changed no later than now")]
async fn first_last_changed_by_now(world: &mut ManagerNotes) {
    let at = first(world).changed_at;
    let now = now_in_millis(world).await;
    assert!(at.to_millis() <= now, "{at:?}");
}

/// The slugs taken, as they were looked for.
///
/// # Panics
///
/// Where nothing has been looked for.
fn the_taken(world: &ManagerNotes) -> &[String] {
    world.taken.as_ref().expect("Nothing has been looked for.")
}

/// Checks `slug` is among the slugs taken.
///
/// # Panics
///
/// Where nothing has been looked for, or where `slug` is not among the slugs taken.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among the slugs taken")]
fn slug_taken(world: &mut ManagerNotes, slug: String) {
    assert!(the_taken(world).contains(&slug), "{:?}", world.taken);
}

/// Checks no slugs are taken.
///
/// # Panics
///
/// Where nothing has been looked for, or where a slug is taken.
#[then(expr = "no slugs are taken")]
fn nothing_taken(world: &mut ManagerNotes) {
    assert!(the_taken(world).is_empty(), "{:?}", world.taken);
}

// What is kept beside what the list answers -------------------------------------------------------

/// Checks the description kept for the note added with `title` is `said`.
///
/// # Panics
///
/// Where no note was added called `title`, where no row is kept for it or its description is empty,
/// where the scenario's database cannot be made or reached, or where the description kept is
/// another.
#[then(expr = "the description kept for the manager note {string} is {string}")]
async fn description_kept(world: &mut ManagerNotes, title: String, said: String) {
    assert_eq!(world.kept(&title, "description").await, said);
}

// Reading one -------------------------------------------------------------------------------------

/// As a row kept before the table held descriptions is, which has none.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not take the change.
#[given(expr = "the note was kept before descriptions were")]
async fn kept_before_descriptions(world: &mut ManagerNotes) {
    let standing = world.standing().await;
    sqlx::query("update manager_notes_by_tournament set description = null")
        .execute(&mut standing.database.connect().await)
        .await
        .expect("kept as it was");
}

/// Reads the manager note of the tournament called `name` at `slug`, keeping what it answers or
/// what it was refused with.
///
/// # Panics
///
/// Where the scenario's database cannot be made.
#[when(expr = "the manager note of {string} at {string} is read")]
async fn read(world: &mut ManagerNotes, name: String, slug: String) {
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let read = standing
        .unit_of_work
        .in_transaction(|| async { read_model.read(&tournament, &slug).await })
        .await
        .map_err(|failure| failure.to_string());
    world.read = Some(read);
}

/// The note that was read.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, or where no note was read.
fn the_read(world: &ManagerNotes) -> &ManagerNoteRead {
    world
        .read
        .as_ref()
        .expect("Nothing has been read.")
        .as_ref()
        .unwrap_or_else(|failure| panic!("It was refused: {failure}"))
        .as_ref()
        .expect("No note was read.")
}

/// Checks reading the note answered no note.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, or where a note was read.
#[then(expr = "no note is read")]
fn none_read(world: &mut ManagerNotes) {
    assert_eq!(world.read, Some(Ok(None)));
}

/// Checks reading the note was refused as not kept yet.
///
/// # Panics
///
/// Where reading the note was not refused, or was refused for another reason.
#[then(expr = "the note is refused as not kept yet")]
fn refused_as_not_kept(world: &mut ManagerNotes) {
    let Some(Err(failure)) = &world.read else {
        panic!("It was not refused: {:?}", world.read);
    };
    assert!(failure.contains("not kept yet"), "{failure}");
}

/// Checks the note read is titled `title`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// is titled otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read is {string}")]
fn read_titled(world: &mut ManagerNotes, title: String) {
    assert_eq!(the_read(world).title, title);
}

/// Checks the note read is the one added with `title`.
///
/// # Panics
///
/// Where no note was added called `title`, where nothing has been read, where reading it was
/// refused, where no note was read, or where another note was read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read is the one added as {string}")]
fn read_is_added(world: &mut ManagerNotes, title: String) {
    let (_, id, _) = world
        .added
        .iter()
        .find(|(added, _, _)| *added == title)
        .unwrap_or_else(|| panic!("No note was added called {title}."));
    assert_eq!(the_read(world).id, id.value());
}

/// Checks the note read is at `slug`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// is at another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read is at {string}")]
fn read_at(world: &mut ManagerNotes, slug: String) {
    assert_eq!(the_read(world).slug, slug);
}

/// Checks the note read says `said`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// says something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read says {string}")]
fn read_says(world: &mut ManagerNotes, said: String) {
    assert_eq!(the_read(world).description, said);
}

/// Checks the note read was written at `moment`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// was written at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read was written at {string}")]
fn read_written_at(world: &mut ManagerNotes, moment: String) {
    assert_eq!(the_read(world).written_at.to_iso_string(), moment);
}

/// Checks the note read was never edited.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// was edited.
#[then(expr = "the note read was never edited")]
fn read_never_edited(world: &mut ManagerNotes) {
    assert_eq!(the_read(world).last_edited_at, None);
}

/// Checks the note read was last edited at `moment`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// was never edited or last edited at another moment.
#[then(expr = "the note read was last edited at {string}")]
fn read_edited_at(world: &mut ManagerNotes, moment: String) {
    assert_eq!(
        the_read(world)
            .last_edited_at
            .map(ReadOnlyDate::to_iso_string),
        Some(moment)
    );
}

/// Checks the note read last changed at `moment`.
///
/// # Panics
///
/// Where nothing has been read, where reading it was refused, where no note was read, or where it
/// last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the note read last changed at {string}")]
fn read_changed_at(world: &mut ManagerNotes, moment: String) {
    assert_eq!(the_read(world).changed_at.to_iso_string(), moment);
}
