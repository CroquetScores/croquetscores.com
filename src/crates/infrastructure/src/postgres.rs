//! What the application asks to be kept, kept in Postgres: the events, the sessions, the email queue and the rest
//! that is written in the transaction of the request that writes it. The read models are apart, in
//! `read_models`.

pub mod anonymisings;
pub mod email_queue;
pub mod emails_written;
pub mod event_store;
pub mod failed_sign_ins;
pub mod handled_requests;
pub mod help_search_index;
pub mod password_reset_askings;
pub mod sessions;
pub mod tournament_events;
pub mod world_ranking_players;
