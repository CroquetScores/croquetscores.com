//! What the application asks of the world outside it: a trait for each place it keeps something,
//! sends something or asks something, which the infrastructure implements and the application
//! names. Beside them are what crosses with them, such as the codes the database is refused with.
//! Nothing here says how any of it is done.

pub mod api_keys;
pub mod breached_passwords;
pub mod database_access;
pub mod database_busy;
pub mod database_unreachable;
pub mod email_address_hasher;
pub mod email_queue;
pub mod email_sender;
pub mod email_writer;
pub mod emails_written;
pub mod error_log;
pub mod event_store;
pub mod failed_sign_ins;
pub mod games;
pub mod handled_requests;
pub mod help_search_index;
pub mod links;
pub mod password_hasher;
pub mod password_reset_askings;
pub mod players_representing;
pub mod projection;
pub mod server_log;
pub mod sessions;
pub mod transactions;
pub mod world_ranking_countries;
pub mod world_ranking_lists;
pub mod world_ranking_players;
