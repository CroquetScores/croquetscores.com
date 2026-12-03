//! A tournament's commentaries, kept in step with every append, with their titles, slugs, writers
//! and when each last changed. Every page of a tournament asks for them, and starting a commentary
//! asks which titles and slugs are taken.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentaryChanged, CommentaryListed, TournamentCommentaries,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::unit_of_work::UnitOfWork;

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
        .map_err(|failure| failure.code())?
        .to_millis())
}

impl CommentariesByTournament {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl Projection<Event> for CommentariesByTournament {
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        for event in events {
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
                    changed_at: ReadOnlyDate::from_millis(changed_at)
                        .map_err(|failure| failure.code())?,
                })
            })
            .collect()
    }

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
                    changed_at: ReadOnlyDate::from_millis(changed_at)
                        .map_err(|failure| failure.code())?,
                })
            })
            .collect()
    }
}
