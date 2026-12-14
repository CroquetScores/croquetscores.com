//! How an event is written down to be kept, and made again when it is read back.
//!
//! What is kept of an event is a name and what it says as JSON, which is all the events table holds.
//! Which names there are, and which event each is, belongs to whatever keeps them: the site's events
//! are the domain's, and an example's are its own.

use croquetscores_domain::refused::Refused;
use serde_json::Value;

/// An event as it is kept: the name it is kept under, and what it says.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptEvent {
    /// The name the kind of event is kept under.
    pub name: String,
    /// What the event says.
    pub data: Value,
}

/// The kinds of event a store knows, by name.
pub trait EventRegistry: Send + Sync + 'static {
    /// The kind of event this writes down and reads back.
    type Event: Send + Sync + 'static;

    /// `event` as it is kept.
    ///
    /// # Errors
    ///
    /// `EventStore.UnknownEvent` for a kind that could be kept but never read back, so is not kept.
    ///
    /// # Panics
    ///
    /// An implementation may, where `event` cannot be written down at all, and says when.
    fn write_down(&self, event: &Self::Event) -> Result<KeptEvent, Refused>;

    /// The event kept as `kept`.
    ///
    /// # Errors
    ///
    /// `EventStore.UnknownEvent` for a name that is not a kind this knows.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn read_back(&self, kept: &KeptEvent) -> Result<Self::Event, Refused>;
}
