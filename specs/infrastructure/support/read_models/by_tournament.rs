//! The world of the commentaries by tournament, and its steps: commentaries' events made as a
//! feature names them, projected into the read model on a database of the scenario's own, each
//! append in a request of its own, as the projecting store makes one; and what it answers read
//! back. Included by the steps of the read model's feature.

// The steps, a module for each part.
#[path = "by_tournament/reading_one.rs"]
mod reading_one;
#[path = "by_tournament/what_it_answers.rs"]
mod what_it_answers;
#[path = "by_tournament/what_was_done.rs"]
mod what_was_done;

#[path = "../../../domain/support/lookup.rs"]
#[allow(dead_code)]
mod lookup;

use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::{
    CommentaryChanged, CommentaryListed, CommentaryRead,
};
use cucumber::World;
use lookup::Lookup;
use std::sync::Arc;

use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::commentaries_by_tournament::CommentariesByTournament;
use serde_json::json;

use crate::database::ScenarioDatabase;

/// What the commentaries are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<CommentariesByTournament>,
    /// The accounts' read model beside it, since whether a writer was forgotten is asked of that
    /// and not kept by the commentaries.
    accounts: Arc<AccountsByEmailAddress>,
}

/// Whoever writes, where nothing turns on it.
const WRITER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

#[derive(Default, World)]
pub struct Commentaries {
    pub standing: Option<Standing>,
    /// The moment the next event says it happened at.
    now: Option<String>,
    /// The tournaments the scenario has named, by name.
    tournaments: Vec<(String, TournamentId)>,
    /// Every commentary started, and its events, in the order they were started. A step names the
    /// latest started with a title, as a commentary started again with a title another gave up is
    /// the one that has it.
    started: Vec<(String, CommentaryId, Vec<Event>)>,
    /// Every comment added, by what it first said.
    comments: Vec<(String, CommentId)>,
    /// Whether a rebuild takes the commentaries' streams the latest started first.
    latest_first: bool,
    /// What the last rebuild failed with, kept for the step that asks, since a scenario can be
    /// about whether it failed.
    rebuild_failed: Option<String>,
    /// The accounts the scenario has forgotten, each with the events of its stream.
    forgotten: Vec<(String, Vec<Event>)>,
    /// What the last looking for answered: the commentaries as they are listed, whoever wrote
    /// them.
    found: Vec<CommentaryListed>,
    /// What the last looking for answered: the commentaries as a reader is shown them, no
    /// forgotten writer's among them.
    shown: Vec<CommentaryChanged>,
    /// What the last looking for the titles and slugs taken answered.
    taken: Option<CommentariesTaken>,
    /// What the last reading of one commentary answered.
    read: Lookup<CommentaryRead>,
}

impl std::fmt::Debug for Commentaries {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Commentaries")
            .field("found", &self.found)
            .field("shown", &self.shown)
            .field("taken", &self.taken)
            .field("read", &self.read)
            .field("rebuild_failed", &self.rebuild_failed)
            .finish_non_exhaustive()
    }
}

impl Commentaries {
    /// The read model and what it is asked through, stood up on a database of the scenario's own
    /// the first time anything asks.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says.
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            let read_model = Arc::new(CommentariesByTournament::new(Arc::clone(&unit_of_work)));
            // Its hasher is never asked for a hash here, since an event says its own.
            let accounts = Arc::new(AccountsByEmailAddress::new(
                Arc::clone(&unit_of_work),
                Arc::new(KeyedEmailAddressHasher::new("a key no scenario turns on")),
            ));
            self.standing = Some(Standing {
                database,
                unit_of_work,
                read_model,
                accounts,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    /// The moment the next event says it happened at.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment.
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

    /// Nothing is asked of a read model whose rebuild failed, since what it answers would be what
    /// was there before, and a scenario would pass on it.
    ///
    /// # Panics
    ///
    /// Where the last rebuild failed.
    fn assert_not_failed_rebuild(&self) {
        assert_eq!(self.rebuild_failed, None, "The rebuild failed.");
    }

    /// Projects `events` of `stream` into the read model, the first of them being event `first`, in
    /// a request of its own.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says,
    /// or projecting fails.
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
    /// Where in `started` the commentary a step names by `title` is.
    ///
    /// # Panics
    ///
    /// Where no commentary was started called `title`.
    fn started_called(&self, title: &str) -> usize {
        self.started
            .iter()
            .rposition(|(started, _, _)| started == title)
            .unwrap_or_else(|| panic!("No commentary was started called {title}."))
    }

    /// The comment that first said `text`.
    ///
    /// # Panics
    ///
    /// Where no comment has said `text`.
    fn comment_said(&self, text: &str) -> CommentId {
        self.comments
            .iter()
            .find(|(said, _)| said == text)
            .map_or_else(
                || panic!("No comment has said {text}."),
                |(_, id)| id.clone(),
            )
    }

    /// Appends an event of `name` to the commentary started with `title`, at the scenario's moment,
    /// as its writer, and projects it. Where it is not `kept`, it is projected and left out of the
    /// stream, as if the read model held what no stream does.
    ///
    /// # Panics
    ///
    /// Where the scenario has said no moment, `name` and what it says are not an event the site
    /// reads, no commentary was started called `title`, the scenario's database cannot be made or
    /// reached, as `ScenarioDatabase::create` says, or projecting fails. Otherwise never in
    /// practice: only where `Event::from_stored` does, and it says why it does not.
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

/// The slug a commentary's start gives it, where nothing else has it.
fn slug_of(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}
