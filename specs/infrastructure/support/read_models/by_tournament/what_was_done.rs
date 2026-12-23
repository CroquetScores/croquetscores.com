//! The world and steps of the tournaments read model, in `support/read_models/by_tournament.rs`:
//! what was done.

use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryId};
use cucumber::{given, then, when};
use serde_json::json;
use std::sync::Arc;

use super::{Commentaries, WRITER, slug_of};

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Commentaries, moment: String) {
    world.now = Some(moment);
}

/// Starts the commentary `title` on the tournament `name`, at the slug its title gives it.
///
/// # Panics
///
/// As `Commentaries::start` does: where the scenario has said no moment, the scenario's database
/// cannot be made or reached, or projecting fails.
#[given(expr = "the commentary {string} is started on the tournament {string}")]
pub(super) async fn started(world: &mut Commentaries, title: String, name: String) {
    let slug = slug_of(&title);
    world.start(title, &name, slug, WRITER, true).await;
}

/// Starts the commentary `title` on the tournament `name`, written by `writer`, at the slug its
/// title gives it.
///
/// # Panics
///
/// As `Commentaries::start` does: where the scenario has said no moment, the scenario's database
/// cannot be made or reached, or projecting fails.
#[given(expr = "the commentary {string} is started on the tournament {string} by {string}")]
async fn started_by(world: &mut Commentaries, title: String, name: String, writer: String) {
    let slug = slug_of(&title);
    world.start(title, &name, slug, &writer, true).await;
}

/// The account's events projected into the accounts' read model, as the projecting store does on
/// an append: registered first where the scenario has not, since the read model can only say an
/// account it has heard of was forgotten.
///
/// # Panics
///
/// Where the scenario has said no moment, the scenario's database cannot be made or reached, or the
/// accounts' read model does not take the events. Otherwise never in practice: only where
/// `Event::from_stored` does, and it says why it does not.
#[given(expr = "the account {string} is forgotten")]
async fn account_forgotten(world: &mut Commentaries, account: String) {
    let said = |name: &str, more: serde_json::Value| {
        let mut data = json!({"createdBy": account, "occurredAt": world.moment()});
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        Event::from_stored(name, &data).expect("an event")
    };
    let mut events = Vec::new();
    let known = world
        .forgotten
        .iter()
        .position(|(known, _)| *known == account);
    if known.is_none() {
        events.push(said(
            "account-registered",
            json!({
                "emailAddress": format!("{account}@example.com"),
                "emailAddressHash": format!("the hash of {account}"),
            }),
        ));
    }
    events.push(said("account-forgotten", json!({})));
    let at = known.unwrap_or_else(|| {
        world.forgotten.push((account.clone(), Vec::new()));
        world.forgotten.len() - 1
    });
    let stream = &mut world.forgotten[at].1;
    let first = u64::try_from(stream.len()).expect("a count") + 1;
    stream.extend(events.iter().cloned());
    let standing = world.standing().await;
    let accounts = Arc::clone(&standing.accounts);
    standing
        .unit_of_work
        .in_transaction(|| async { accounts.project(&account, first, &events).await })
        .await
        .expect("projected");
}

/// A second commentary with a title another had, found at a slug of its own, since the first keeps
/// the slug it was found at when its title changes.
///
/// # Panics
///
/// As `Commentaries::start` does: where the scenario has said no moment, the scenario's database
/// cannot be made or reached, or projecting fails.
#[given(
    expr = "the commentary {string} is started again on the tournament {string}, found at {string}"
)]
async fn started_again(world: &mut Commentaries, title: String, name: String, slug: String) {
    world.start(title, &name, slug, WRITER, true).await;
}

/// What a read model can hold that no stream does, as one left over from before, which a rebuild
/// must not keep.
///
/// # Panics
///
/// As `Commentaries::start` does: where the scenario has said no moment, the scenario's database
/// cannot be made or reached, or projecting fails.
#[given(
    expr = "the read model holds the commentary {string} on the tournament {string} that no stream has"
)]
async fn held_by_no_stream(world: &mut Commentaries, title: String, name: String) {
    let slug = slug_of(&title);
    world.start(title, &name, slug, WRITER, false).await;
}

impl Commentaries {
    /// Starts the commentary `title` on the tournament `name`, found at `slug`, written by
    /// `writer`; steps after it name it by `title`. Where it is not `kept`, it is projected and in
    /// no stream, as if the read model held what no stream does.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment, the scenario's database cannot be made or reached, as
    /// `ScenarioDatabase::create` says, or projecting fails. Otherwise never in practice: only
    /// where `Event::from_stored` does, and it says why it does not.
    pub(super) async fn start(
        &mut self,
        title: String,
        name: &str,
        slug: String,
        writer: &str,
        kept: bool,
    ) {
        let tournament = self.tournament_called(name);
        let event = Event::from_stored(
            "commentary-started",
            &json!({
                "createdBy": writer,
                "occurredAt": self.moment(),
                "tournamentId": tournament.value(),
                "title": title,
                "slug": slug,
                "writer": writer,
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
/// Changes the title of the commentary started as `title` to `to`.
///
/// # Panics
///
/// Where the scenario has said no moment, no commentary was started called `title`, the scenario's
/// database cannot be made or reached, or projecting fails. Otherwise never in practice: only where
/// `Event::from_stored` does, and it says why it does not.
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
/// Adds the comment `text` to the commentary started as `title`.
///
/// # Panics
///
/// As `Commentaries::append_to` does: where the scenario has said no moment, no commentary was
/// started called `title`, the scenario's database cannot be made or reached, or projecting fails.
#[given(expr = "the comment {string} is added to {string}")]
async fn comment_added(world: &mut Commentaries, text: String, title: String) {
    let id = CommentId::mint();
    world.comments.push((text.clone(), id.clone()));
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, true)
        .await;
}

/// The same id as the comment that first said `text` in another commentary, which a comment of one
/// commentary may share with one of another's, since each is named within its own stream.
///
/// # Panics
///
/// Where no comment has said `text`, or as `Commentaries::append_to` does: where the scenario has
/// said no moment, no commentary was started called `title`, the scenario's database cannot be made
/// or reached, or projecting fails.
#[given(expr = "the comment {string} is added to {string} with the same id")]
async fn comment_added_with_the_same_id(world: &mut Commentaries, text: String, title: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, true)
        .await;
}

/// What a read model can hold of a commentary that its stream does not, which a rebuild must not
/// keep.
///
/// # Panics
///
/// As `Commentaries::append_to` does: where the scenario has said no moment, no commentary was
/// started called `title`, the scenario's database cannot be made or reached, or projecting fails.
#[given(expr = "the read model holds the comment {string} in {string} that its stream does not")]
async fn comment_held_by_no_stream(world: &mut Commentaries, text: String, title: String) {
    let id = CommentId::mint();
    world.comments.push((text.clone(), id.clone()));
    let data = json!({"commentId": id.value(), "text": text});
    world
        .append_to(&title, "commentary-comment-added", data, false)
        .await;
}

/// Edits the comment that first said `text`, in the commentary started as `title`, to say `to`.
///
/// # Panics
///
/// Where no comment has said `text`, or as `Commentaries::append_to` does: where the scenario has
/// said no moment, no commentary was started called `title`, the scenario's database cannot be made
/// or reached, or projecting fails.
#[given(expr = "the comment {string} in {string} is edited to {string}")]
async fn comment_edited(world: &mut Commentaries, text: String, title: String, to: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value(), "text": to});
    world
        .append_to(&title, "commentary-comment-edited", data, true)
        .await;
}

/// Deletes the comment that first said `text` from the commentary started as `title`.
///
/// # Panics
///
/// Where no comment has said `text`, or as `Commentaries::append_to` does: where the scenario has
/// said no moment, no commentary was started called `title`, the scenario's database cannot be made
/// or reached, or projecting fails.
#[given(expr = "the comment {string} in {string} is deleted")]
async fn comment_deleted(world: &mut Commentaries, text: String, title: String) {
    let id = world.comment_said(&text);
    let data = json!({"commentId": id.value()});
    world
        .append_to(&title, "commentary-comment-deleted", data, true)
        .await;
}

/// Projects every commentary's events into the read model again, each stream from its first event.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or projecting fails.
#[when(expr = "every commentary's events are projected again")]
async fn projected_again(world: &mut Commentaries) {
    for (_, id, events) in world.started.clone() {
        world.project(id.value().to_owned(), 1, events).await;
    }
}

#[given(expr = "the commentaries' streams are to be rebuilt the latest started first")]
pub(super) fn latest_first(world: &mut Commentaries) {
    world.latest_first = true;
}

/// Emptied, then each stream in turn, as rebuilding the read models does, in one transaction. An
/// account's stream is handed over with the commentaries', as a rebuild hands a read model every
/// stream there is, and the accounts' own read model is left as it was.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says. A
/// rebuild that fails is kept for the steps after it, and does not panic here.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut Commentaries) {
    let mut streams: Vec<(String, Vec<Event>)> = world
        .started
        .iter()
        .map(|(_, id, events)| (id.value().to_owned(), events.clone()))
        .collect();
    if world.latest_first {
        streams.reverse();
    }
    streams.extend(world.forgotten.iter().cloned());
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let outcome = standing
        .unit_of_work
        .in_transaction(|| {
            // Its writes kept back and sent together, as a rebuild of the read models keeps
            // them (`read_models/rebuild.feature`).
            standing.unit_of_work.batching_writes(|| async {
                read_model.clear().await?;
                for (id, events) in &streams {
                    read_model.rebuild_from_stream(id, events).await?;
                }
                Ok(())
            })
        })
        .await;
    world.rebuild_failed = outcome.err().map(|failure| failure.to_string());
}

/// Checks the last rebuild did not fail.
///
/// # Panics
///
/// Where it failed.
#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut Commentaries) {
    world.assert_not_failed_rebuild();
}
