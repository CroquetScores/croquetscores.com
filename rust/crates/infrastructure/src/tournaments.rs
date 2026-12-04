//! Each tournament once, with what is true of it whoever asks (`tournaments.feature`): the read
//! model every list of tournaments is joined to, so that a tournament changed is one row changed
//! rather than one in each list.
//!
//! Each competition is held beside them, once, with the tournament it is in, whether it counts
//! towards the world rankings and whether it is archived: what is in it is held by
//! `TournamentContents`, which writes to the row this makes. A competition's own events are not
//! held here yet, so when one last changed is when it was added.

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

    /// Empties its tables, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        sqlx::query("truncate tournaments, competitions")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept. A
    /// tournament and its competitions are written from the tournament's own stream alone, so
    /// which stream is handed over first changes nothing.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }

    // Kept as it is first projected, since a competition is added once and its rules are changed
    // by the events that update it. A competition archived before this is projected again stays
    // archived for the same reason.
    async fn competition_added(
        &self,
        tournament: &str,
        competition: &str,
        world_rankings: bool,
        at: i64,
    ) -> Result<(), Failure> {
        sqlx::query(
            "insert into competitions (competition_id, tournament_id, world_rankings, changed_at)
             values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
             on conflict (competition_id) do update
               set tournament_id = excluded.tournament_id,
                   world_rankings = excluded.world_rankings,
                   changed_at = greatest(competitions.changed_at, excluded.changed_at)
             where competitions.tournament_id is null",
        )
        .bind(competition)
        .bind(tournament)
        .bind(world_rankings)
        .bind(at)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    // `sql` written to the competition, with `value` as its second value.
    async fn competition_set(
        &self,
        sql: &'static str,
        competition: &str,
        value: bool,
    ) -> Result<(), Failure> {
        sqlx::query(sql)
            .bind(competition)
            .bind(value)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    // What projecting and rebuilding both do, since a rebuild hands over the events a projection
    // was handed, and each is written so that writing it twice leaves what writing it once did.
    async fn project_events(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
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
                Event::BlockAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::KnockoutAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::SwissAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::TestAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::BlockUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::KnockoutUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::SwissUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::TestUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::CompetitionArchived(archived) => {
                    self.competition_set(ARCHIVED, &archived.competition_id, true)
                        .await?;
                }
                Event::CompetitionRestored(restored) => {
                    self.competition_set(ARCHIVED, &restored.competition_id, false)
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

const WORLD_RANKINGS: &str =
    "update competitions set world_rankings = $2 where competition_id = $1";
const ARCHIVED: &str = "update competitions set archived = $2 where competition_id = $1";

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
        self.project_events(stream, events).await
    }
}
