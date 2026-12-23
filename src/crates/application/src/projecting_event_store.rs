//! An event store that keeps every read model in step with the events as they are appended, rather
//! than leaving a separate process to catch up with them.
//!
//! Every event appended is given to every projection as part of the append, in the same transaction,
//! so a command either records what happened and brings every read model up to date with it, or does
//! neither. A read model is never behind, and there is no half-done middle, no worker to supervise
//! and no checkpoint to drift. What that costs is that every append waits for every projection.
//!
//! It stands in front of whichever store keeps the events, so that anything appending is projected
//! without having to ask, and nothing can append around the projections by forgetting to.

use async_trait::async_trait;

use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;
use crate::ports::events::projection::Projection;

/// An event store with projections in front of the one that keeps the events.
pub struct ProjectingEventStore<S: EventStore> {
    store: S,
    projections: Vec<Box<dyn Projection<S::Event>>>,
}

impl<S: EventStore> std::fmt::Debug for ProjectingEventStore<S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ProjectingEventStore")
            .finish_non_exhaustive()
    }
}

impl<S: EventStore> ProjectingEventStore<S> {
    /// `store` with `projections` given everything appended to it, in the order they are given here.
    #[must_use]
    pub fn new(store: S, projections: Vec<Box<dyn Projection<S::Event>>>) -> Self {
        Self { store, projections }
    }
}

#[async_trait]
impl<S: EventStore> EventStore for ProjectingEventStore<S> {
    type Event = S::Event;

    /// Appends, and then gives what was appended to every projection in turn. An append the store
    /// refuses fails before any projection is given anything, since nothing happened; a projection
    /// that fails fails the append, and the transaction around it takes the events back as well.
    /// Until it does, they are in the transaction with whatever the projections before it wrote, so a
    /// request whose append failed here fails with it, and does not carry on in that transaction.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` or `Projection::project` does, as each says an
    /// implementation may.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[S::Event],
    ) -> Result<(), Failure> {
        self.store
            .append_events(stream, expected_version, events)
            .await?;
        for projection in &self.projections {
            projection
                .project(stream, expected_version + 1, events)
                .await?;
        }
        Ok(())
    }

    async fn events(&self, stream: &str) -> Result<Vec<S::Event>, Failure> {
        self.store.events(stream).await
    }
}
