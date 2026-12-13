//! The site's own kinds of event, as the domain names them, written down and read back for the
//! event store.

use croquetscores_domain::events::{Event, ReadError};
use croquetscores_domain::refused::Refused;

use crate::event_registry::{EventRegistry, KeptEvent};

/// The registry of the site's events.
#[derive(Debug, Clone, Copy, Default)]
pub struct SiteEvents;

impl EventRegistry for SiteEvents {
    type Event = Event;

    /// `event` as it is kept.
    ///
    /// # Panics
    ///
    /// Never in practice: an event is made of what JSON can say, as `Event::data` says.
    fn write_down(&self, event: &Event) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: event.name().to_owned(),
            data: event.data(),
        })
    }

    /// Read leniently: a key the domain has no field for is passed over rather than refused, since
    /// a rollback to the old site may append one this does not know, and refusing it would leave
    /// its whole stream unreadable.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Event::from_stored_leniently` does, and it says why it does
    /// not.
    fn read_back(&self, kept: &KeptEvent) -> Result<Event, Refused> {
        match Event::from_stored_leniently(&kept.name, &kept.data) {
            Ok((event, _passed_over)) => Ok(event),
            Err(ReadError::UnknownName(name)) => Err(Refused::new(
                "EventStore.UnknownEvent",
                format!(
                    "The stream holds an event kept as \"{name}\", which is not a kind this store knows."
                ),
            )),
            Err(failure) => Err(Refused::new(failure.code(), format!("{failure:?}"))),
        }
    }
}
