//! Every address a tournament has ever been found at, kept in step with every append, so that no
//! address is ever given to two tournaments. An address stays after its tournament has moved on,
//! since an old link still leads there.
//!
//! It keeps the year each tournament is in beside them, and the one it was in before, since the
//! addresses cannot say what came before the last one when a tournament moves back to one it had.
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournament_operations::TournamentAddresses;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentsByAddress {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentsByAddress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsByAddress")
            .finish_non_exhaustive()
    }
}

// Where a tournament is in the years: the one it is in, and the one it was in before it came into
// that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Years {
    year: i32,
    previous: Option<i32>,
}

// What creating or updating a tournament says of where it is found: the address, the start, and
// when it happened. Nothing else a tournament records moves it.
fn placing(event: &Event) -> Option<(&str, &str, &str)> {
    match event {
        Event::TournamentCreated(created) => Some((
            created.address.as_str(),
            created.starts.as_str(),
            created.occurred_at.as_str(),
        )),
        Event::TournamentUpdated(updated) => Some((
            updated.address.as_str(),
            updated.starts.as_str(),
            updated.occurred_at.as_str(),
        )),
        _ => None,
    }
}

// The year a tournament starts in, which is the year the list of a year finds it in, read as the
// address reads it (`TournamentAddress::year_of`), so that the two agree. Said loudly where it is
// not a moment, or not a year the read model holds, since the append would otherwise fail at the
// insert with no word of which tournament it was.
fn year_of(stream: &str, starts: &str) -> Result<i32, Failure> {
    ReadOnlyDate::from_iso_string(starts)
        .ok()
        .and_then(|moment| i32::try_from(moment.utc_year()).ok())
        .ok_or_else(|| format!("The start {starts} of {stream} is not a year's.").into())
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

impl TournamentsByAddress {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its tables, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn clear(&self) -> Result<(), Failure> {
        sqlx::query("truncate tournaments_by_address, tournament_years")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept,
    /// each projected as it was when it was appended. An address once held is held for good, so
    /// the tournament that holds it is the same whichever stream is read first.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            self.hold_addresses(stream, std::slice::from_ref(event))
                .await?;
        }
        self.keep_years(stream, events, None).await
    }

    // A tournament found where it was found before already holds the address. One found where
    // another tournament was, which two requests at once could each have decided without seeing
    // the other, fails the whole append: the insert leaves an address with whoever holds it, so the
    // holder is asked for afterwards, and one that is another tournament is the failure.
    async fn hold_addresses(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for (address, _, occurred_at) in events.iter().filter_map(placing) {
            let mut connection = self.unit_of_work.connection()?;
            // Never later than now, as a read model's moments never are, since an event can say
            // anything.
            sqlx::query(
                "insert into tournaments_by_address (address, tournament_id, changed_at)
                 values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
                 -- Held already, the address is held as it was, its moment too, by whichever
                 -- tournament holds it, which is asked next.
                 on conflict (address) do nothing",
            )
            .bind(address)
            .bind(stream)
            .bind(millis_of(occurred_at)?)
            .execute(connection.get())
            .await?;
            let holder: Option<String> = sqlx::query_scalar(
                "select tournament_id from tournaments_by_address where address = $1",
            )
            .bind(address)
            .fetch_optional(connection.get())
            .await?;
            if holder.as_deref() != Some(stream) {
                return Err(format!("{address} already leads to another tournament.").into());
            }
        }
        Ok(())
    }

    async fn years_of(&self, stream: &str) -> Result<Option<Years>, Failure> {
        let row: Option<(i32, Option<i32>)> = sqlx::query_as(
            "select year, previous_year from tournament_years where tournament_id = $1",
        )
        .bind(stream)
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        Ok(row.map(|(year, previous)| Years { year, previous }))
    }

    // Worked out in memory from where the tournament was and written once, so that making it again
    // reads nothing and a rebuild's writes stay together. Its moment is when it came into the year
    // it is in, so nothing is written where it is still in the year it was in.
    async fn keep_years(
        &self,
        stream: &str,
        events: &[Event],
        from: Option<Years>,
    ) -> Result<(), Failure> {
        let mut now = from;
        let mut came_in_at = None;
        for (_, starts, occurred_at) in events.iter().filter_map(placing) {
            let year = year_of(stream, starts)?;
            if now.is_none_or(|was| was.year != year) {
                now = Some(Years {
                    year,
                    previous: now.map(|was| was.year),
                });
                came_in_at = Some(millis_of(occurred_at)?);
            }
        }
        let (Some(now), Some(at)) = (now, came_in_at) else {
            return Ok(());
        };
        sqlx::query(
            "insert into tournament_years (tournament_id, year, previous_year, changed_at)
             values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
             on conflict (tournament_id) do update
               set year = excluded.year,
                   previous_year = excluded.previous_year,
                   changed_at = excluded.changed_at",
        )
        .bind(stream)
        .bind(now.year)
        .bind(now.previous)
        .bind(at)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for TournamentsByAddress {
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
        self.hold_addresses(stream, events).await?;
        let from = self.years_of(stream).await?;
        self.keep_years(stream, events, from).await
    }
}

#[async_trait]
impl TournamentAddresses for TournamentsByAddress {
    /// The tournament found at `address`, written as "2026/ac/spring-open", now or before, or
    /// nothing where no tournament has ever been found there.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn tournament_at(&self, address: &str) -> Result<Option<TournamentId>, Failure> {
        let found: Option<String> = sqlx::query_scalar(
            "select tournament_id from tournaments_by_address where address = $1",
        )
        .bind(address)
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        found
            .map(|id| {
                TournamentId::from_str(&id).map_err(|failure| -> Failure {
                    format!(
                        "The tournament at {address} is held as {id}, which is not a tournament's id: {}.",
                        failure.code()
                    )
                    .into()
                })
            })
            .transpose()
    }

    /// Every address in `year` and `sport` that a tournament other than `tournament` has ever been
    /// found at, written as "2026/ac/spring-open".
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn taken_in(
        &self,
        year: i64,
        sport: Sport,
        tournament: &TournamentId,
    ) -> Result<HashSet<String>, Failure> {
        let taken: Vec<String> = sqlx::query_scalar(
            "select address from tournaments_by_address
              where address like $1 and tournament_id <> $2",
        )
        .bind(format!("{year}/{}/%", sport.code()))
        .bind(tournament.value())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(taken.into_iter().collect())
    }
}
