//! Where events are kept: a stream for each thing that lasts, named by its id, holding every event
//! that ever happened to it in the order it happened.
//!
//! This is what the application wants of a store, and every implementation is held to the same
//! scenarios. It cannot read across streams, because no command or query has any business doing so.
//! What kind of event it keeps is the implementation's to say, since the site's events are the
//! domain's and an example's are its own. Asking it waits, since what keeps events is somewhere
//! else.

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// Where events are kept.
#[async_trait]
pub trait EventStore: Send + Sync + 'static {
    /// The kind of event this keeps.
    type Event: Send + Sync + 'static;

    /// Appends `events` to the stream, which must be at `expected_version`: the number of events it
    /// holds, 0 for one nobody has written to. Nothing is appended when the store refuses an
    /// append. What a store in front of this adds, such as projections, can fail after the events
    /// are appended, and then it is the request's transaction that takes them back.
    ///
    /// # Errors
    ///
    /// `EventStore.Concurrency` when the stream is not at `expected_version`, which a caller retries
    /// by loading the thing again and deciding again; `EventStore.NothingToAppend` when there is
    /// nothing to append; or the store's own failure.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Self::Event],
    ) -> Result<(), Failure>;

    /// Every event in the stream, in the order it was appended, none where nobody has written to it.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn events(&self, stream: &str) -> Result<Vec<Self::Event>, Failure>;
}

// A store shared by reference is the store, so that a repository and whatever else appends can
// stand on the one store rather than each on a copy. A store of a kind not known until it is made,
// as one a scenario is handed, is shared the same way.
#[async_trait]
impl<S: EventStore + ?Sized> EventStore for std::sync::Arc<S> {
    type Event = S::Event;

    /// Appends to the store shared.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Self::Event],
    ) -> Result<(), Failure> {
        self.as_ref()
            .append_events(stream, expected_version, events)
            .await
    }

    async fn events(&self, stream: &str) -> Result<Vec<Self::Event>, Failure> {
        self.as_ref().events(stream).await
    }
}
