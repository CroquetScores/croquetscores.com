//! What the application asks for and the world supplies: where events are kept, and the unit of
//! work they are kept inside. Nothing here is named by the domain or the application, which only
//! name what they ask for.

pub mod argon2_password_hasher;
pub mod argon2id;
pub mod event_registry;
pub mod have_i_been_pwned_passwords;
pub mod imported_password_hasher;
pub mod old_site_password_hasher;
pub mod postgres_event_store;
pub mod postgres_handled_requests;
pub mod transaction_behaviour;
pub mod unit_of_work;
