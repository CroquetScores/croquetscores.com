//! A tournament's commentaries, kept in step with every append, with their titles, slugs, writers
//! and when each last changed, and beside them their comments. Every page of a tournament asks for
//! the commentaries and starting a commentary asks which titles and slugs are taken, and neither
//! selects a comment: only reading one commentary, for its own page, does.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentRead, CommentaryChanged, CommentaryListed, CommentaryRead, TournamentCommentaries,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::unit_of_work::UnitOfWork;

// A commentary's row as a rebuild works it out from its stream, before it is written, its moments
// in milliseconds.
struct Row {
    tournament_id: String,
    title: String,
    slug: String,
    writer_id: String,
    started_at: i64,
    changed_at: i64,
}

/// The read model.
pub struct CommentariesByTournament {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for CommentariesByTournament {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CommentariesByTournament")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

impl CommentariesByTournament {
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
        sqlx::query("truncate commentaries_by_tournament, commentary_comments")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of the commentary `stream` again from `events`, its events in the order they
    /// were kept. The streams can come in any order, since the store keeps none between them.
    ///
    /// The commentary's row is worked out from its whole stream and written once, rather than
    /// written event by event as projecting does. A title can pass from one commentary to another,
    /// and no two hold it at once; but written event by event, a stream taken before another could
    /// give a title to the second while the first still held it, which the table refuses. Written
    /// as its whole stream leaves it, no two commentaries hold one title at once.
    ///
    /// # Errors
    ///
    /// The database's own failure, or an event whose moment cannot be read.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        let mut row: Option<Row> = None;
        for event in events {
            match event {
                // A stream the domain keeps is started once. Were one started again, the second
                // would change nothing, as it changes nothing when projected.
                Event::CommentaryStarted(started) if row.is_none() => {
                    let at = millis_of(&started.occurred_at)?;
                    row = Some(Row {
                        tournament_id: started.tournament_id.clone(),
                        title: started.title.clone(),
                        slug: started.slug.clone(),
                        writer_id: started.writer.clone(),
                        started_at: at,
                        changed_at: at,
                    });
                }
                Event::CommentaryTitleChanged(changed) => {
                    if let Some(row) = row.as_mut() {
                        row.title.clone_from(&changed.title);
                    }
                }
                // As projecting counts them: a comment added or edited, the latest moment kept.
                Event::CommentaryCommentAdded(added) => {
                    if let Some(row) = row.as_mut() {
                        row.changed_at = row.changed_at.max(millis_of(&added.occurred_at)?);
                    }
                }
                Event::CommentaryCommentEdited(edited) => {
                    if let Some(row) = row.as_mut() {
                        row.changed_at = row.changed_at.max(millis_of(&edited.occurred_at)?);
                    }
                }
                _ => {}
            }
            // A comment's row is its own, so it can be written as its event comes.
            self.project_comment(stream, event).await?;
        }
        let Some(row) = row else { return Ok(()) };
        // Never later than now, as projecting keeps them.
        sqlx::query(
            "insert into commentaries_by_tournament
                    (commentary_id, tournament_id, title, slug, writer_id, started_at, changed_at)
             values ($1, $2, $3, $4, $5,
                     least(to_timestamp($6 / 1000.0), now()),
                     least(to_timestamp($7 / 1000.0), now()))",
        )
        .bind(stream)
        .bind(&row.tournament_id)
        .bind(&row.title)
        .bind(&row.slug)
        .bind(&row.writer_id)
        .bind(row.started_at)
        .bind(row.changed_at)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    // A comment kept as its events say, in the place it was first kept in, its moments never later
    // than now. Safe to run twice: a comment added again is the row it already has, an edit sets
    // what the event says, which is what the stream's last edit leaves when the whole stream is
    // given again in order, and a second deleting finds the comment already gone.
    async fn project_comment(&self, stream: &str, event: &Event) -> Result<(), Failure> {
        match event {
            Event::CommentaryCommentAdded(added) => {
                sqlx::query(
                    "insert into commentary_comments
                            (commentary_id, comment_id, text, created_at, changed_at)
                     values ($1, $2, $3,
                             least(to_timestamp($4 / 1000.0), now()),
                             least(to_timestamp($4 / 1000.0), now()))
                     on conflict (commentary_id, comment_id) do nothing",
                )
                .bind(stream)
                .bind(&added.comment_id)
                .bind(&added.text)
                .bind(millis_of(&added.occurred_at)?)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
            Event::CommentaryCommentEdited(edited) => {
                sqlx::query(
                    "update commentary_comments
                        set text = $3, changed_at = least(to_timestamp($4 / 1000.0), now())
                      where commentary_id = $1 and comment_id = $2",
                )
                .bind(stream)
                .bind(&edited.comment_id)
                .bind(&edited.text)
                .bind(millis_of(&edited.occurred_at)?)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
            Event::CommentaryCommentDeleted(deleted) => {
                sqlx::query(
                    "delete from commentary_comments where commentary_id = $1 and comment_id = $2",
                )
                .bind(stream)
                .bind(&deleted.comment_id)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for CommentariesByTournament {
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
        for event in events {
            self.project_comment(stream, event).await?;
            if let Event::CommentaryTitleChanged(changed) = event {
                // Set to what the event says, which is what the stream's last change leaves when
                // the whole stream is given again in order. Its slug is kept, so that every link
                // to it still finds it.
                sqlx::query(
                    "update commentaries_by_tournament set title = $2 where commentary_id = $1",
                )
                .bind(stream)
                .bind(&changed.title)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            } else if let Some(at) = match event {
                Event::CommentaryCommentAdded(added) => Some(&added.occurred_at),
                Event::CommentaryCommentEdited(edited) => Some(&edited.occurred_at),
                _ => None,
            } {
                // What was there before is no longer all there is to read, so the commentary last
                // changed when a comment was added or edited, and a later moment is kept over an
                // earlier one whichever comes first. A comment taken away changes nothing a reader
                // has not already read, so deleting one is not counted, nor is a changed title.
                sqlx::query(
                    "update commentaries_by_tournament
                        set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now()))
                      where commentary_id = $1",
                )
                .bind(stream)
                .bind(millis_of(at)?)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            } else if let Event::CommentaryStarted(started) = event {
                // Never later than now, as a read model's moments never are, since an event can
                // say anything. Safe to run twice: a commentary started again is the row it
                // already has.
                sqlx::query(
                    "insert into commentaries_by_tournament
                            (commentary_id, tournament_id, title, slug, writer_id,
                             started_at, changed_at)
                     values ($1, $2, $3, $4, $5,
                             least(to_timestamp($6 / 1000.0), now()),
                             least(to_timestamp($6 / 1000.0), now()))
                     on conflict (commentary_id) do nothing",
                )
                .bind(stream)
                .bind(&started.tournament_id)
                .bind(&started.title)
                .bind(&started.slug)
                .bind(&started.writer)
                .bind(millis_of(&started.occurred_at)?)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TournamentCommentaries for CommentariesByTournament {
    /// The titles and slugs the tournament's commentaries have taken, those of a forgotten writer's
    /// among them, so that a link kept to one never leads to somebody else's words.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn taken(
        &self,
        tournament: &TournamentId,
        except: Option<&CommentaryId>,
    ) -> Result<CommentariesTaken, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // Held by a lock of the tournament's own until the request ends, taken before anything is
        // read, so that a second asking waits for the first's work to be kept and then reads what
        // it took.
        sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("commentaries-taken:{}", tournament.value()))
            .execute(connection.get())
            .await?;
        let rows: Vec<(String, String)> = sqlx::query_as(
            "select title, slug from commentaries_by_tournament
              where tournament_id = $1 and commentary_id is distinct from $2",
        )
        .bind(tournament.value())
        .bind(except.map(CommentaryId::value))
        .fetch_all(connection.get())
        .await?;
        let (titles, slugs) = rows.into_iter().unzip();
        Ok(CommentariesTaken { titles, slugs })
    }

    /// Each commentary of `tournament` with when it last changed, the most recently started first,
    /// its writer not forgotten: a reader is shown nothing of a forgotten writer's.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<CommentaryChanged>, Failure> {
        // The writer's account as the accounts' read model has it, so that the commentary is not
        // found once it is forgotten, whichever stream a rebuild took first. A forgotten account
        // is the one row there that holds no address, and the rows are written in the transaction
        // of the append, so this is never behind.
        let rows: Vec<(String, i64)> = sqlx::query_as(
            "select commentary_id, round(extract(epoch from changed_at) * 1000)::bigint
               from commentaries_by_tournament c
              where tournament_id = $1
                and not exists (
                      select 1 from accounts_by_email_address a
                       where a.account_id = c.writer_id
                         and a.email_address_hash is null)
              order by started_at desc, commentary_id",
        )
        .bind(tournament.value())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(|(id, changed_at)| {
                Ok(CommentaryChanged {
                    id,
                    changed_at: ReadOnlyDate::from_millis(changed_at).map_err(as_refusal)?,
                })
            })
            .collect()
    }

    /// The tournament's commentaries, the most recently started first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn listed(&self, tournament: &TournamentId) -> Result<Vec<CommentaryListed>, Failure> {
        let rows: Vec<(String, String, String, String, i64)> = sqlx::query_as(
            "select commentary_id, title, slug, writer_id,
                    round(extract(epoch from changed_at) * 1000)::bigint
               from commentaries_by_tournament
              where tournament_id = $1
              order by started_at desc, commentary_id",
        )
        .bind(tournament.value())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(|(id, title, slug, writer, changed_at)| {
                Ok(CommentaryListed {
                    id,
                    title,
                    slug,
                    writer,
                    changed_at: ReadOnlyDate::from_millis(changed_at).map_err(as_refusal)?,
                })
            })
            .collect()
    }

    /// The commentary of `tournament` found at `slug`, with its comments, or nothing where no
    /// commentary of it has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<CommentaryRead>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let found: Option<(String, String, String, String)> = sqlx::query_as(
            "select commentary_id, title, slug, writer_id
               from commentaries_by_tournament
              where tournament_id = $1 and slug = $2",
        )
        .bind(tournament.value())
        .bind(slug)
        .fetch_optional(connection.get())
        .await?;
        let Some((id, title, slug, writer)) = found else {
            return Ok(None);
        };
        let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
            "select comment_id, text,
                    round(extract(epoch from created_at) * 1000)::bigint,
                    round(extract(epoch from changed_at) * 1000)::bigint
               from commentary_comments
              where commentary_id = $1
              order by position",
        )
        .bind(&id)
        .fetch_all(connection.get())
        .await?;
        let comments = rows
            .into_iter()
            .map(|(id, text, created_at, changed_at)| {
                let at = |millis| ReadOnlyDate::from_millis(millis).map_err(as_refusal);
                Ok(CommentRead {
                    id,
                    text,
                    written_at: at(created_at)?,
                    // A comment changes only by being edited, so one that has changed since it was
                    // made was edited then. One edited at the very moment it was made reads as
                    // never edited, which a clock that moves does not let happen.
                    last_edited_at: if changed_at > created_at {
                        Some(at(changed_at)?)
                    } else {
                        None
                    },
                })
            })
            .collect::<Result<_, Failure>>()?;
        Ok(Some(CommentaryRead {
            id,
            title,
            slug,
            writer,
            comments,
        }))
    }
}
