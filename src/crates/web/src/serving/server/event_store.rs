//! The composition root, in `serving/server.rs`: the event store the site keeps its events in,
//! which the test control can turn off.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_infrastructure::events::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use std::fmt;
use std::sync::Arc;

/// Where every event is kept, with every projection given each as it is appended.
pub type ApplicationEventStore<R> = SiteEventStore<ProjectingEventStore<PostgresEventStore<R>>>;

/// The store a site is handed: on a site given a token, one whose reads the test control can
/// refuse, and on any other the store itself, so that nothing can make a real site refuse anything
/// (`event_store_with_refusable_reads.rs`).
///
/// One type for both, rather than the application being made over either, since the application
/// is made before it is known which the settings ask for and is named by one type everywhere it is
/// handed on. Which it is is chosen once, as the application is built, and never changes.
///
/// Its `Debug` writes out which of the two it is.
pub enum SiteEventStore<S> {
    /// The store itself, on a site given no token.
    Itself(S),
    /// The store behind one whose reads can be refused, on a site given a token. Shared with the
    /// test control, which tells it.
    Refusable(Arc<EventStoreWithRefusableReads<S>>),
}

impl<S> fmt::Debug for SiteEventStore<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Itself(_) => "SiteEventStore::Itself",
            Self::Refusable(_) => "SiteEventStore::Refusable",
        })
    }
}

#[async_trait]
impl<S: EventStore> EventStore for SiteEventStore<S> {
    type Event = S::Event;

    /// Appends `events` to the store it is.
    ///
    /// # Panics
    ///
    /// Where the store it is does, as `EventStore::append_events` says an implementation may.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Self::Event],
    ) -> Result<(), Failure> {
        match self {
            Self::Itself(store) => store.append_events(stream, expected_version, events).await,
            Self::Refusable(store) => store.append_events(stream, expected_version, events).await,
        }
    }

    async fn events(&self, stream: &str) -> Result<Vec<Self::Event>, Failure> {
        match self {
            Self::Itself(store) => store.events(stream).await,
            Self::Refusable(store) => store.events(stream).await,
        }
    }
}
