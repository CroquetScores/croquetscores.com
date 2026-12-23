//! Loads a thing that lasts by its id, and saves what happened to it, over the event store. One of
//! these serves every kind of thing alike: each kind says only how it is rebuilt from its id and its
//! events, and everything else is shared, so there is nothing to write per kind but that.

use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::id::Id;

use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;

/// How one kind of thing is rebuilt from the stream its id names.
type Rebuild<S> = Box<
    dyn Fn(Id<<S as State>::Kind>, &[<S as State>::Event]) -> Result<AggregateRoot<S>, Failure>
        + Send
        + Sync,
>;

/// Loads and saves one kind of thing.
pub struct AggregateRepository<S: State, E> {
    store: E,
    rebuild: Rebuild<S>,
}

impl<S: State, E> std::fmt::Debug for AggregateRepository<S, E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AggregateRepository")
            .finish_non_exhaustive()
    }
}

impl<S: State, E: EventStore<Event = S::Event>> AggregateRepository<S, E> {
    /// A repository of things rebuilt by `rebuild`, kept in `store`.
    pub fn new(
        store: E,
        rebuild: impl Fn(Id<S::Kind>, &[S::Event]) -> Result<AggregateRoot<S>, Failure>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            store,
            rebuild: Box::new(rebuild),
        }
    }

    /// The thing `id` names, rebuilt from its stream, or nothing when nobody has saved one: a thing
    /// with no events never happened. What that means, an account that does not exist or a
    /// tournament somebody mistyped, is for the command to say.
    ///
    /// # Errors
    ///
    /// The store's failure, or the failure of rebuilding the thing from what it holds.
    pub async fn load(&self, id: &Id<S::Kind>) -> Result<Option<AggregateRoot<S>>, Failure> {
        let events = self.store.events(id.value()).await?;
        if events.is_empty() {
            return Ok(None);
        }
        (self.rebuild)(id.clone(), &events).map(Some)
    }

    /// Keeps what `thing` recorded since it was loaded, expecting its stream to be where it was then,
    /// so that of two commands that decided from the same history only the first is kept: the second
    /// is refused with `EventStore.Concurrency`, and it is for that command to load the thing again
    /// and decide again. A thing that recorded nothing keeps nothing.
    ///
    /// The thing hands over what it recorded only once it has been appended. Handed over first, a
    /// refused append would leave it holding nothing, and what it recorded would be gone without
    /// anyone having seen it refused. Appended is not committed, though: a command that saves a thing
    /// and then fails, or whose transaction cannot commit, has its append taken back while the thing
    /// has handed over all the same. Such a thing is loaded again to be tried again, as a thing
    /// refused for concurrency is, and is never saved a second time.
    ///
    /// # Errors
    ///
    /// The store's refusal, such as `EventStore.Concurrency`, or its failure.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may.
    pub async fn save(&self, thing: &mut AggregateRoot<S>) -> Result<(), Failure> {
        if thing.recorded().is_empty() {
            return Ok(());
        }
        self.store
            .append_events(
                thing.id().value(),
                thing.expected_version(),
                thing.recorded(),
            )
            .await?;
        let _kept = thing.hand_over();
        Ok(())
    }
}
