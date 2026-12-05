//! An event store that can be told to refuse reads for the work that has been marked, and no
//! other work (test_control_event_store.feature, in the web tier's specs). It is what lets a
//! scenario hold the public API to the read models: the API's requests are marked as they
//! arrive, and a read of the events inside one fails that request instead of quietly working.
//!
//! Per piece of work and not for the store as a whole, because a read of the events is wrong for
//! a request to the API and perfectly right for a command: the same store serves both, and the
//! only thing that tells them apart is whose work it is. Only reads are refused, so what is marked
//! goes on appending.
//!
//! The mark is held in a task-local slot, as the unit of work holds a request's transaction
//! (unit_of_work.rs), so that it is carried down every call the work makes, across every wait,
//! without any call being handed it. What the work hands to a task of its own is not carried, as
//! the transaction is not: nothing a request does spawns one that reads the events.
//!
//! Only a site with the test control is to be given one, and a site in production is handed the
//! store itself, so that nothing here can make a real site refuse anything.

use std::fmt;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use tokio::task::futures::TaskLocalFuture;

tokio::task_local! {
    // Set for the whole of a piece of marked work, and nowhere else.
    static MARKED: ();
}

/// What a read by marked work fails with while it is told not to read.
///
/// A failure of its own and not a refusal with a code, as the TypeScript site's is an `Error` and
/// not a domain error: a refusal is something a reader was told no to, and answered as such, where
/// this is the site doing what it must not, and answered as the site's own fault.
#[derive(Debug)]
pub struct EventsReadByMarkedWork {
    stream: String,
}

impl fmt::Display for EventsReadByMarkedWork {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The events of {} were read by work that is to read the read models only.",
            self.stream
        )
    }
}

impl std::error::Error for EventsReadByMarkedWork {}

/// The store given, whose reads by marked work can be refused.
#[derive(Debug)]
pub struct EventStoreWithRefusableReads<S> {
    store: S,
    // Shared by every request the site serves at once, since it is the scenario that says it, and
    // not any one request.
    refused: AtomicBool,
}

impl<S> EventStoreWithRefusableReads<S> {
    /// `store`, with every read allowed until it is told otherwise.
    pub fn new(store: S) -> Self {
        Self {
            store,
            refused: AtomicBool::new(false),
        }
    }

    /// Whether a read by marked work is refused from now on.
    pub fn refuse(&self, refused: bool) {
        self.refused.store(refused, Ordering::SeqCst);
    }

    /// Reads are allowed again, as a site that was never told is.
    pub fn reset(&self) {
        self.refuse(false);
    }

    /// `work` marked, together with everything it goes on to do while it is awaited.
    pub fn marked<F: Future>(&self, work: F) -> TaskLocalFuture<(), F> {
        MARKED.scope((), work)
    }
}

#[async_trait]
impl<S: EventStore> EventStore for EventStoreWithRefusableReads<S> {
    type Event = S::Event;

    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Self::Event],
    ) -> Result<(), Failure> {
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    async fn get_events(&self, stream: &str) -> Result<Vec<Self::Event>, Failure> {
        if self.refused.load(Ordering::SeqCst) && MARKED.try_with(|()| ()).is_ok() {
            return Err(Box::new(EventsReadByMarkedWork {
                stream: stream.to_owned(),
            }));
        }
        self.store.get_events(stream).await
    }
}
