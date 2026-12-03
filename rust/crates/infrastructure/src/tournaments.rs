//! Each tournament once, with what is true of it whoever asks (`tournaments.feature`): the read
//! model every list of tournaments is joined to, so that a tournament changed is one row changed
//! rather than one in each list.
//!
//! Only the tournaments are held here so far. The competitions, which the TypeScript site holds
//! beside them, come with the operations that add them.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct Tournaments {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for Tournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tournaments")
            .finish_non_exhaustive()
    }
}

impl Tournaments {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// When an event happened, which every event says.
fn occurred_at(event: &Event) -> Result<i64, Failure> {
    let written = event
        .data()
        .get("occurredAt")
        .and_then(|moment| moment.as_str().map(str::to_owned))
        .ok_or("An event says no moment.")?;
    Ok(ReadOnlyDate::from_iso_string(&written)
        .map_err(|failure| failure.code())?
        .to_millis())
}

#[async_trait]
impl Projection<Event> for Tournaments {
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        // Only a tournament's own stream is held here.
        if !stream.starts_with("tournament/") {
            return Ok(());
        }
        for event in events {
            let at = occurred_at(event)?;
            match event {
                // The website is written only here, since a tournament keeps the one it was
                // created on however it is updated afterwards. Written so that writing it twice
                // leaves what writing it once did, which is what makes projecting the same events
                // again change nothing.
                Event::TournamentCreated(created) => {
                    sqlx::query(
                        "insert into tournaments
                           (tournament_id, website, name, starts, finishes, address, country,
                            region, sport, national, international, changed_at)
                         values ($1, $3, $4, $5::date, $6::date, $7, $8, $9, $10, $11, $12,
                                 least(to_timestamp($2 / 1000.0), now()))
                         on conflict (tournament_id) do update
                           set name = excluded.name, starts = excluded.starts,
                               finishes = excluded.finishes, address = excluded.address,
                               country = excluded.country, region = excluded.region,
                               sport = excluded.sport, national = excluded.national,
                               international = excluded.international",
                    )
                    .bind(stream)
                    .bind(at)
                    .bind(&created.website)
                    .bind(&created.name)
                    .bind(&created.starts)
                    .bind(&created.finishes)
                    .bind(&created.address)
                    .bind(&created.country)
                    .bind(&created.region)
                    .bind(&created.sport)
                    .bind(created.national)
                    .bind(created.international)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                Event::TournamentUpdated(updated) => {
                    sqlx::query(
                        "update tournaments
                            set name = $3, starts = $4::date, finishes = $5::date, address = $6,
                                country = $7, region = $8, sport = $9, national = $10,
                                international = $11
                          where tournament_id = $1",
                    )
                    .bind(stream)
                    .bind(at)
                    .bind(&updated.name)
                    .bind(&updated.starts)
                    .bind(&updated.finishes)
                    .bind(&updated.address)
                    .bind(&updated.country)
                    .bind(&updated.region)
                    .bind(&updated.sport)
                    .bind(updated.national)
                    .bind(updated.international)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                Event::TournamentArchived(_) | Event::TournamentRestored(_) => {
                    // Archived at the moment of the archiving, which is what the API says of an
                    // archived tournament. Restored, it has none, so that one archived again says
                    // when it was archived last.
                    sqlx::query(
                        "update tournaments
                            set archived = $3,
                                archived_at = case when $3 then least(to_timestamp($2 / 1000.0), now()) end
                          where tournament_id = $1",
                    )
                    .bind(stream)
                    .bind(at)
                    .bind(matches!(event, Event::TournamentArchived(_)))
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                _ => {}
            }
            // A tournament has changed when anything was kept of its own events: the later of what
            // is there and the event's moment, so that writing it twice, or in another order,
            // leaves what writing it once did. The moment is no later than now, which is when the
            // row is written, since an event may say it happened after it was written, as those
            // imported from the old sites did, and a row given that moment would be told of by
            // every answer of what has changed since.
            sqlx::query(
                "update tournaments
                    set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now()))
                  where tournament_id = $1",
            )
            .bind(stream)
            .bind(at)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        }
        Ok(())
    }
}
