// The world of the commentaries by tournament, and its steps: commentaries' events made as a
// feature names them, projected into the read model on a database of the scenario's own, each
// append in a request of its own, as the projecting store makes one; and what it answers read
// back. Included by the steps of the read model's feature.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentRead, CommentaryListed, CommentaryRead, TournamentCommentaries as _,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::json;

use crate::database::ScenarioDatabase;

// What the commentaries are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<CommentariesByTournament>,
}

// Whoever writes, where nothing turns on it.
const WRITER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

#[derive(Default, World)]
pub struct Commentaries {
    pub standing: Option<Standing>,
    // The moment the next event says it happened at.
    now: Option<String>,
    // The tournaments the scenario has named, by name.
    tournaments: Vec<(String, TournamentId)>,
    // Every commentary started, and its events, in the order they were started. A step names the
    // latest started with a title, as a commentary started again with a title another gave up is
    // the one that has it.
    started: Vec<(String, CommentaryId, Vec<Event>)>,
    // Every comment added, by what it first said.
    comments: Vec<(String, CommentId)>,
    // Whether a rebuild takes the commentaries' streams the latest started first.
    latest_first: bool,
    // What the last rebuild failed with, kept for the step that asks, since a scenario can be
    // about whether it failed.
    rebuild_failed: Option<String>,
    // What the last looking for answered.
    found: Vec<CommentaryListed>,
    taken: Option<CommentariesTaken>,
    // What the last reading of one commentary answered, once one has been read.
    read: Option<Option<CommentaryRead>>,
}

impl std::fmt::Debug for Commentaries {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Commentaries")
            .field("found", &self.found)
            .field("taken", &self.taken)
            .field("read", &self.read)
            .field("rebuild_failed", &self.rebuild_failed)
            .finish_non_exhaustive()
    }
}

impl Commentaries {
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            let read_model = Arc::new(CommentariesByTournament::new(Arc::clone(&unit_of_work)));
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

    fn tournament_called(&mut self, name: &str) -> TournamentId {
        if let Some((_, id)) = self.tournaments.iter().find(|(called, _)| called == name) {
            return id.clone();
        }
        let id = TournamentId::mint();
        self.tournaments.push((name.to_owned(), id.clone()));
        id
    }

    // Nothing is asked of a read model whose rebuild failed, since what it answers would be what
    // was there before, and a scenario would pass on it.
    fn assert_not_failed_rebuild(&self) {
        assert_eq!(self.rebuild_failed, None, "The rebuild failed.");
    }

    async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        standing
            .unit_of_work
            .in_transaction(|| async { read_model.project(&stream, first, &events).await })
            .await
            .expect("projected");
    }
}

impl Commentaries {
    // Where in `started` the commentary a step names by `title` is.
    fn started_called(&self, title: &str) -> usize {
        self.started
            .iter()
            .rposition(|(started, _, _)| started == title)
            .unwrap_or_else(|| panic!("No commentary was started called {title}."))
    }

    fn comment_said(&self, text: &str) -> CommentId {
        self.comments
            .iter()
            .find(|(said, _)| said == text)
            .map(|(_, id)| id.clone())
            .unwrap_or_else(|| panic!("No comment has said {text}."))
    }

    // Appends an event of `name` to the commentary started with `title`, at the scenario's moment,
    // as its writer, and projects it. Where it is not `kept`, it is projected and left out of the
    // stream, as if the read model held what no stream does.
    async fn append_to(&mut self, title: &str, name: &str, more: serde_json::Value, kept: bool) {
        let mut data = json!({"createdBy": WRITER, "occurredAt": self.moment()});
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        let event = Event::from_stored(name, &data).expect("an event");
        let at = self.started_called(title);
        let (_, id, events) = &mut self.started[at];
        if kept {
            events.push(event.clone());
        }
        let (stream, first) = (
            id.value().to_owned(),
            u64::try_from(events.len()).expect("a count"),
        );
        self.project(stream, first, vec![event]).await;
    }
}

// The slug a commentary's start gives it, where nothing else has it.
fn slug_of(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

// What was done ----------------------------------------------------------------------------------

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Commentaries, moment: String) {
    world.now = Some(moment);
}

#[given(expr = "the commentary {string} is started on the tournament {string}")]
async fn started(world: &mut Commentaries, title: String, name: String) {
    let slug = slug_of(&title);
    world.start(title, &name, slug, true).await;
}

// A second commentary with a title another had, found at a slug of its own, since the first keeps
// the slug it was found at when its title changes.
#[given(
    expr = "the commentary {string} is started again on the tournament {string}, found at {string}"
)]
async fn started_again(world: &mut Commentaries, title: String, name: String, slug: String) {
    world.start(title, &name, slug, true).await;
}

// What a read model can hold that no stream does, as one left over from before, which a rebuild
// must not keep.
#[given(
    expr = "the read model holds the commentary {string} on the tournament {string} that no stream has"
)]
async fn held_by_no_stream(world: &mut Commentaries, title: String, name: String) {
    let slug = slug_of(&title);
    world.start(title, &name, slug, false).await;
}

impl Commentaries {
    // Starts the commentary `title` on the tournament `name`, found at `slug`; steps after it name it
    // by `title`. Where it is not `kept`, it is projected and in no stream, as if the read model
    // held what no stream does.
    async fn start(&mut self, title: String, name: &str, slug: String, kept: bool) {
        let tournament = self.tournament_called(name);
        let event = Event::from_stored(
            "commentary-started",
            &json!({
                "createdBy": WRITER,
                "occurredAt": self.moment(),
                "tournamentId": tournament.value(),
                "title": title,
                "slug": slug,
                "writer": WRITER,
            }),
        )
        .expect("an event");
        let id = CommentaryId::mint();
        if kept {
            self.started.push((title, id.clone(), vec![event.clone()]));
        }
        self.project(id.value().to_owned(), 1, vec![event]).await;
    }
}

// Named by the title it was started with, as a scenario goes on naming it.
#[given(expr = "the title of {string} is changed to {string}")]
async fn title_changed(world: &mut Commentaries, title: String, to: String) {
    let event = Event::from_stored(
        "commentary-title-changed",
        &json!({
            "createdBy": WRITER,
            "occurredAt": world.moment(),
            "title": to,
        }),
    )
    .expect("an event");
    let at = world.started_called(&title);
    let (_, id, events) = &mut world.started[at];
    events.push(event.clone());
    let (stream, first) = (
        id.value().to_owned(),
        u64::try_from(events.len()).expect("a count"),
    );
    world.project(stream, first, vec![event]).await;
}

// Each comment is named by what it first said, so that the steps after it find it.
#[given(expr = "the comment {string} is added to {string}")]
async fn comment_added(world: &mut Commentaries, text: String, title: String) {
    let id = CommentId::mint();
    world.comments.push((text.clone(), id.clone()));
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, true)
        .await;
}

// The same id as the comment that first said `text` in another commentary, which a comment of one
// commentary may share with one of another's, since each is named within its own stream.
#[given(expr = "the comment {string} is added to {string} with the same id")]
async fn comment_added_with_the_same_id(world: &mut Commentaries, text: String, title: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, true)
        .await;
}

// What a read model can hold of a commentary that its stream does not, which a rebuild must not
// keep.
#[given(expr = "the read model holds the comment {string} in {string} that its stream does not")]
async fn comment_held_by_no_stream(world: &mut Commentaries, text: String, title: String) {
    let id = CommentId::mint();
    world.comments.push((text.clone(), id.clone()));
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, false)
        .await;
}

#[given(expr = "the comment {string} in {string} is edited to {string}")]
async fn comment_edited(world: &mut Commentaries, text: String, title: String, to: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value(), "text": to});
    world
        .append_to(&title, "commentary-comment-edited", data, true)
        .await;
}

#[given(expr = "the comment {string} in {string} is deleted")]
async fn comment_deleted(world: &mut Commentaries, text: String, title: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value()});
    world
        .append_to(&title, "commentary-comment-deleted", data, true)
        .await;
}

#[when(expr = "every commentary's events are projected again")]
async fn projected_again(world: &mut Commentaries) {
    for (_, id, events) in world.started.clone() {
        world.project(id.value().to_owned(), 1, events).await;
    }
}

#[given(expr = "the commentaries' streams are to be rebuilt the latest started first")]
fn latest_first(world: &mut Commentaries) {
    world.latest_first = true;
}

// Emptied, then each stream in turn, as rebuilding the read models does, in one transaction.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut Commentaries) {
    let mut streams: Vec<(CommentaryId, Vec<Event>)> = world
        .started
        .iter()
        .map(|(_, id, events)| (id.clone(), events.clone()))
        .collect();
    if world.latest_first {
        streams.reverse();
    }
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let outcome = standing
        .unit_of_work
        .in_transaction(|| async {
            read_model.clear().await?;
            for (id, events) in &streams {
                read_model.rebuild_from_stream(id.value(), events).await?;
            }
            Ok(())
        })
        .await;
    world.rebuild_failed = outcome.err().map(|failure| failure.to_string());
}

#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut Commentaries) {
    world.assert_not_failed_rebuild();
}

// What it answers -------------------------------------------------------------------------------

#[when(expr = "the commentaries of {string} are looked for")]
async fn looked_for(world: &mut Commentaries, name: String) {
    world.assert_not_failed_rebuild();
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    world.found = standing
        .unit_of_work
        .in_transaction(|| async { read_model.listed(&tournament).await })
        .await
        .expect("looked for");
}

#[when(expr = "the titles and slugs taken by the commentaries of {string} are looked for")]
async fn taken_looked_for(world: &mut Commentaries, name: String) {
    world.look_for_taken(&name, None).await;
}

// As the commentary started with the title `title` asks, which is not told of its own.
#[when(
    expr = "the titles and slugs taken by the commentaries of {string} other than {string} are looked for"
)]
async fn taken_looked_for_by(world: &mut Commentaries, name: String, title: String) {
    let asking = world.started[world.started_called(&title)].1.clone();
    world.look_for_taken(&name, Some(asking)).await;
}

impl Commentaries {
    async fn look_for_taken(&mut self, name: &str, except: Option<CommentaryId>) {
        self.assert_not_failed_rebuild();
        let tournament = self.tournament_called(name);
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        self.taken = Some(
            standing
                .unit_of_work
                .in_transaction(|| async { read_model.taken(&tournament, except.as_ref()).await })
                .await
                .expect("looked for"),
        );
    }
}

fn found<'a>(world: &'a Commentaries, title: &str) -> &'a CommentaryListed {
    world
        .found
        .iter()
        .find(|listed| listed.title == title)
        .unwrap_or_else(|| panic!("{title} is not found: {:?}", world.found))
}

#[then(expr = "the commentary {string} is found")]
fn is_found(world: &mut Commentaries, title: String) {
    found(world, &title);
}

#[then(expr = "the first commentary found is {string}")]
fn first_found(world: &mut Commentaries, title: String) {
    assert_eq!(
        world.found.first().map(|listed| listed.title.as_str()),
        Some(title.as_str())
    );
}

#[then(expr = "the second commentary found is {string}")]
fn second_found(world: &mut Commentaries, title: String) {
    assert_eq!(
        world.found.get(1).map(|listed| listed.title.as_str()),
        Some(title.as_str())
    );
}

#[then(expr = "no commentaries are found")]
fn none_found(world: &mut Commentaries) {
    assert!(world.found.is_empty(), "{:?}", world.found);
}

#[then(expr = "{int} commentary is found")]
fn count_found(world: &mut Commentaries, count: usize) {
    assert_eq!(world.found.len(), count, "{:?}", world.found);
}

#[then(expr = "the commentary {string} found is at {string}")]
fn found_at(world: &mut Commentaries, title: String, slug: String) {
    assert_eq!(found(world, &title).slug, slug);
}

#[then(expr = "the commentary {string} found is written by {string}")]
fn found_written_by(world: &mut Commentaries, title: String, writer: String) {
    assert_eq!(found(world, &title).writer, writer);
}

#[then(expr = "the commentary {string} found last changed at {string}")]
fn found_last_changed(world: &mut Commentaries, title: String, moment: String) {
    assert_eq!(found(world, &title).changed_at.to_iso_string(), moment);
}

#[then(expr = "the first commentary found last changed at {string}")]
fn first_found_last_changed(world: &mut Commentaries, moment: String) {
    let first = world.found.first().expect("No commentary was found.");
    assert_eq!(first.changed_at.to_iso_string(), moment);
}

#[then(expr = "the commentary {string} found last changed no later than now")]
async fn found_last_changed_by_now(world: &mut Commentaries, title: String) {
    let at = found(world, &title).changed_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at.to_millis() <= now, "{at:?}");
}

fn the_taken(world: &Commentaries) -> &CommentariesTaken {
    world.taken.as_ref().expect("Nothing has been looked for.")
}

#[then(expr = "the title {string} is among those taken")]
fn title_taken(world: &mut Commentaries, title: String) {
    assert!(
        the_taken(world).titles.contains(&title),
        "{:?}",
        world.taken
    );
}

#[then(expr = "the title {string} is not among those taken")]
fn title_not_taken(world: &mut Commentaries, title: String) {
    assert!(
        !the_taken(world).titles.contains(&title),
        "{:?}",
        world.taken
    );
}

#[then(expr = "the slug {string} is not among those taken")]
fn slug_not_taken(world: &mut Commentaries, slug: String) {
    assert!(!the_taken(world).slugs.contains(&slug), "{:?}", world.taken);
}

#[then(expr = "the slug {string} is among those taken")]
fn slug_taken(world: &mut Commentaries, slug: String) {
    assert!(the_taken(world).slugs.contains(&slug), "{:?}", world.taken);
}

#[then(expr = "nothing is taken")]
fn nothing_taken(world: &mut Commentaries) {
    let taken = the_taken(world);
    assert!(
        taken.titles.is_empty() && taken.slugs.is_empty(),
        "{taken:?}"
    );
}

// Reading one ------------------------------------------------------------------------------------

#[when(expr = "the commentary of {string} at {string} is read")]
async fn read(world: &mut Commentaries, name: String, slug: String) {
    world.assert_not_failed_rebuild();
    let tournament = world.tournament_called(&name);
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let read = standing
        .unit_of_work
        .in_transaction(|| async { read_model.read(&tournament, &slug).await })
        .await
        .expect("read");
    world.read = Some(read);
}

fn the_read(world: &Commentaries) -> &CommentaryRead {
    world
        .read
        .as_ref()
        .expect("Nothing has been read.")
        .as_ref()
        .expect("No commentary was read.")
}

// The comment in `which` place, as "first" or "second", of the commentary read.
fn comment_read<'a>(world: &'a Commentaries, which: &str) -> &'a CommentRead {
    let place = match which {
        "first" => 0,
        "second" => 1,
        other => panic!("{other} is no place."),
    };
    the_read(world)
        .comments
        .get(place)
        .unwrap_or_else(|| panic!("No {which} comment was read."))
}

async fn now_in_millis(world: &mut Commentaries) -> i64 {
    let standing = world.standing().await;
    sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now")
}

#[then(expr = "no commentary is read")]
fn none_read(world: &mut Commentaries) {
    assert_eq!(world.read, Some(None));
}

#[then(expr = "the commentary read is {string}")]
fn read_titled(world: &mut Commentaries, title: String) {
    assert_eq!(the_read(world).title, title);
}

#[then(expr = "the commentary read is at {string}")]
fn read_at(world: &mut Commentaries, slug: String) {
    assert_eq!(the_read(world).slug, slug);
}

#[then(expr = "the commentary read is written by {string}")]
fn read_written_by(world: &mut Commentaries, writer: String) {
    assert_eq!(the_read(world).writer, writer);
}

#[then(expr = "the commentary read is the one started as {string}")]
fn read_is_started(world: &mut Commentaries, title: String) {
    let (_, id, _) = &world.started[world.started_called(&title)];
    assert_eq!(the_read(world).id, id.value());
}

#[then(expr = "no comments are read")]
fn no_comments_read(world: &mut Commentaries) {
    assert!(
        the_read(world).comments.is_empty(),
        "{:?}",
        the_read(world).comments
    );
}

#[then(expr = "{int} comment(s) is/are read")]
fn count_read(world: &mut Commentaries, count: usize) {
    assert_eq!(the_read(world).comments.len(), count);
}

#[then(expr = "the {word} comment read says {string}")]
fn comment_says(world: &mut Commentaries, which: String, text: String) {
    assert_eq!(comment_read(world, &which).text, text);
}

#[then(expr = "the {word} comment read is the one added saying {string}")]
fn comment_is_added(world: &mut Commentaries, which: String, text: String) {
    assert_eq!(
        comment_read(world, &which).id,
        world.comment_said(&text).value()
    );
}

#[then(expr = "the {word} comment read was written at {string}")]
fn comment_written_at(world: &mut Commentaries, which: String, moment: String) {
    assert_eq!(
        comment_read(world, &which).written_at.to_iso_string(),
        moment
    );
}

#[then(expr = "the {word} comment read was never edited")]
fn comment_never_edited(world: &mut Commentaries, which: String) {
    assert_eq!(comment_read(world, &which).last_edited_at, None);
}

#[then(expr = "the {word} comment read was last edited at {string}")]
fn comment_edited_at(world: &mut Commentaries, which: String, moment: String) {
    assert_eq!(
        comment_read(world, &which)
            .last_edited_at
            .map(|at| at.to_iso_string()),
        Some(moment)
    );
}

// Not the moment the event says, which can be any, so no later than the database's now.
#[then(expr = "the {word} comment read was written no later than now")]
async fn comment_written_by_now(world: &mut Commentaries, which: String) {
    let at = comment_read(world, &which).written_at;
    assert!(at.to_millis() <= now_in_millis(world).await, "{at:?}");
}

#[then(expr = "the {word} comment read was last edited no later than now")]
async fn comment_edited_by_now(world: &mut Commentaries, which: String) {
    let at = comment_read(world, &which)
        .last_edited_at
        .expect("It was never edited.");
    assert!(at.to_millis() <= now_in_millis(world).await, "{at:?}");
}
