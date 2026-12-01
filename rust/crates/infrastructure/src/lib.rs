//! What the application asks for and the world supplies: where events are kept, and the unit of
//! work they are kept inside. Nothing here is named by the domain or the application, which only
//! name what they ask for.

pub mod event_registry;
pub mod postgres_event_store;
pub mod transaction_behaviour;
pub mod unit_of_work;
