//! How the events are written down and read back: each kind's name and what it says, the site's
//! own kinds, an event store that can be told to refuse reads, and a player's name rewritten out of
//! their tournament's events as they are anonymised. The store itself is in `postgres`.

pub mod event_registry;
pub mod event_store_with_refusable_reads;
pub mod player_event_anonymising;
pub mod site_events;
