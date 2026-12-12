//! A tournament's notes, kept in step with every append, with their titles, slugs, what they say
//! and when each was written and last changed. A description may be 750,000 characters and every
//! page of a tournament asks the list, so the list never selects it.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::manager_note_operations::{
    ManagerNoteHeading, ManagerNoteRead, TournamentManagerNotes,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct ManagerNotesByTournament {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for ManagerNotesByTournament {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ManagerNotesByTournament")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

impl ManagerNotesByTournament {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties the read model, to be rebuilt from the events.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn clear(&self) -> Result<(), Failure> {
        sqlx::query("truncate manager_notes_by_tournament")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the row of the note `stream` again from `events`, its events in the order they were
    /// kept. A note's row depends on its own stream alone, and two notes written at the same
    /// moment are listed by their ids, so the streams can come in any order.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }

    // Each event's part, safe to run twice: a note added again is the row it already has, and an
    // edit or a delete again leaves what it left. Every moment is never later than now, as a read
    // model's moments never are, since an event can say anything.
    async fn project_events(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            match event {
                Event::ManagerNoteAdded(added) => {
                    sqlx::query(
                        "insert into manager_notes_by_tournament
                                (note_id, tournament_id, title, slug, description, created_at,
                                 changed_at)
                         values ($1, $2, $3, $4, $5,
                                 least(to_timestamp($6 / 1000.0), now()),
                                 least(to_timestamp($6 / 1000.0), now()))
                         on conflict (note_id) do nothing",
                    )
                    .bind(stream)
                    .bind(&added.tournament_id)
                    .bind(&added.title)
                    .bind(&added.slug)
                    .bind(&added.description)
                    .bind(millis_of(&added.occurred_at)?)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                Event::ManagerNoteEdited(edited) => {
                    // The title and the description are set to what the event says, which is
                    // what a stream's last edit leaves when the whole stream is given again in
                    // order. The slug is kept, so that every link to the note still finds it.
                    sqlx::query(
                        "update manager_notes_by_tournament
                            set title = $2, description = $3,
                                changed_at = least(to_timestamp($4 / 1000.0), now())
                          where note_id = $1",
                    )
                    .bind(stream)
                    .bind(&edited.title)
                    .bind(&edited.description)
                    .bind(millis_of(&edited.occurred_at)?)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                Event::ManagerNoteDeleted(_) => {
                    // Kept, marked, so that its slug stays taken.
                    sqlx::query(
                        "update manager_notes_by_tournament set deleted = true
                          where note_id = $1",
                    )
                    .bind(stream)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for ManagerNotesByTournament {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }
}

#[async_trait]
impl TournamentManagerNotes for ManagerNotesByTournament {
    /// The notes of `tournament` not deleted, the most recently written first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<ManagerNoteHeading>, Failure> {
        let rows: Vec<(String, String, String, i64, i64)> = sqlx::query_as(
            "select note_id, title, slug,
                    round(extract(epoch from created_at) * 1000)::bigint,
                    round(extract(epoch from changed_at) * 1000)::bigint
               from manager_notes_by_tournament
              where tournament_id = $1 and not deleted
              order by created_at desc, note_id desc",
        )
        .bind(tournament.value())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(|(id, title, slug, written_at, changed_at)| {
                Ok(ManagerNoteHeading {
                    id,
                    title,
                    slug,
                    written_at: ReadOnlyDate::from_millis(written_at).map_err(as_refusal)?,
                    changed_at: ReadOnlyDate::from_millis(changed_at).map_err(as_refusal)?,
                })
            })
            .collect()
    }

    // Held by a lock of the tournament's own until the request ends, taken before anything is
    // read, so that a second asking waits for the first's work to be kept and then reads the
    // slug it took. A lock of the request rather than of rows, since what is guarded is a slug
    // nobody has yet, which no row holds.
    /// Every slug the notes of `tournament` have, deleted or not, since a deleted note's slug is
    /// never given to another.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn slugs_taken_in(&self, tournament: &TournamentId) -> Result<Vec<String>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("manager-notes-taken:{}", tournament.value()))
            .execute(connection.get())
            .await?;
        let slugs: Vec<String> = sqlx::query_scalar(
            "select slug from manager_notes_by_tournament where tournament_id = $1",
        )
        .bind(tournament.value())
        .fetch_all(connection.get())
        .await?;
        Ok(slugs)
    }

    /// The note of `tournament` found at `slug`, with what it says, or nothing where no note of it
    /// not deleted has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<ManagerNoteRead>, Failure> {
        let found: Option<(String, String, String, Option<String>, i64, i64)> = sqlx::query_as(
            "select note_id, title, slug, description,
                    round(extract(epoch from created_at) * 1000)::bigint,
                    round(extract(epoch from changed_at) * 1000)::bigint
               from manager_notes_by_tournament
              where tournament_id = $1 and slug = $2 and not deleted",
        )
        .bind(tournament.value())
        .bind(slug)
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        let Some((id, title, slug, description, created_at, changed_at)) = found else {
            return Ok(None);
        };
        // Kept before descriptions were: one left out would look like a note that says nothing,
        // so the page is refused instead until the read model is made again.
        let Some(description) = description else {
            return Err(
                "The notes' descriptions are not kept yet: the read models are to be made again."
                    .into(),
            );
        };
        let at = |millis| ReadOnlyDate::from_millis(millis).map_err(as_refusal);
        Ok(Some(ManagerNoteRead {
            id,
            title,
            slug,
            description,
            written_at: at(created_at)?,
            // A note changes only by being edited, so one that has changed since it was made was
            // edited then. One edited at the very moment it was made reads as never edited, which
            // a clock that moves does not let happen.
            last_edited_at: if changed_at > created_at {
                Some(at(changed_at)?)
            } else {
                None
            },
            changed_at: at(changed_at)?,
        }))
    }
}
