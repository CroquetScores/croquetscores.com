//! Every event kept of a tournament, read from the events themselves and not from a read model,
//! since what is wanted is what was kept: a manager note that was deleted has gone from its read
//! model and is still among the events.
//!
//! A competition is found by the id its tournament's events give it, and a commentary or a manager
//! note by the tournament its first event names. Both are asked of the events, so that nothing here
//! depends on a read model being up to date, or being there to be rebuilt. Ordered by the number the
//! database gave each event as it was kept, which is the order across every stream.
//!
//! The streams are worked out first and the events read from each by its key. Asked as one
//! condition on the events, with the streams as subqueries joined by or, the planner read every
//! event there is in the order of their numbers and kept the ones that matched, which took most of a
//! second.
//!
//! Read as they were kept and not through the event store, since a tournament's events hold
//! nothing that is sealed, and what is answered is what was kept rather than what the domain makes
//! of it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::events_of_tournament::{
    KeptTournamentEvent, TournamentEvents,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use serde_json::Value;

use crate::unit_of_work::UnitOfWork;

/// The events of each tournament, as they were kept.
pub struct PostgresTournamentEvents {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for PostgresTournamentEvents {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PostgresTournamentEvents")
            .finish_non_exhaustive()
    }
}

impl PostgresTournamentEvents {
    /// The events kept over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl TournamentEvents for PostgresTournamentEvents {
    /// The events of `tournament`, oldest first, in the order they were kept.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<KeptTournamentEvent>, Failure> {
        let rows: Vec<(String, String, Value)> = sqlx::query_as(
            "with streams as (
               select $1::text as stream_id
               union
               select t.data ->> 'competitionId'
                 from events t
                where t.stream_id = $1
                  and t.data ->> 'competitionId' is not null
               union
               select n.stream_id
                 from events n
                where n.data ->> 'tournamentId' = $1
                  and (n.stream_id like 'commentary/%'
                    or n.stream_id like 'manager-note/%'))
             select e.stream_id, e.name, e.data
               from streams s
               join events e on e.stream_id = s.stream_id
              order by e.id",
        )
        .bind(tournament.value())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(rows
            .into_iter()
            .map(|(stream, kind, carried)| KeptTournamentEvent {
                happened_at: carried
                    .get("occurredAt")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                kind,
                stream,
                carried,
            })
            .collect())
    }
}
