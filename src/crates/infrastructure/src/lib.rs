//! What the application asks for and the world supplies: where events are kept, and the unit of
//! work they are kept inside. Nothing here is named by the domain or the application, which only
//! name what they ask for.

pub mod account_event_sealing;
pub mod account_keys;
pub mod batching_connection;
pub mod build_version;
pub mod cli;
pub mod config;
pub mod crypto_api_keys;
pub mod event_registry;
pub mod event_store_with_refusable_reads;
pub mod file_database_access;
pub mod file_email_sender;
pub mod google_open_id_connect;
pub mod journal_server_log;
pub mod keyed_email_address_hasher;
pub mod log_lines;
pub mod maintenance;
pub mod migrate;
mod outside_answer;
pub mod passwords;
pub mod pg_dump;
pub mod pg_restore;
pub mod player_event_anonymising;
pub mod pool;
pub mod postgres;
pub mod read_models;
pub mod read_only_transaction_behaviour;
pub mod recaptcha_reader_check;
pub mod sha256_help_fingerprinter;
pub mod signed_links;
pub mod site_events;
pub mod smtp_email_sender;
pub mod transaction_behaviour;
pub mod unit_of_work;
pub mod unreachable;
pub mod without_address;
pub mod world_rankings;
