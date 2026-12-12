//! The application of the site: what it is asked to do, and what hands each ask to the one thing
//! that deals with it. Nothing here reads a clock, a database or a request from the web, so what is
//! here is carried out the same whatever is in front of it.

#![warn(clippy::pedantic)]
#![warn(missing_debug_implementations)]
#![warn(missing_docs)]

pub mod aggregate_repository;
pub mod api_keys;
pub mod behaviour;
pub mod breached_passwords;
pub mod broken_rule;
pub mod command;
pub mod command_handler;
pub mod command_validator;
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
pub mod failure;
pub mod games;
pub mod handled_requests;
pub mod help_search_index;
pub mod links;
pub mod mediator;
pub mod moments;
pub mod operations;
pub mod password_hasher;
pub mod password_reset_askings;
pub mod players_representing;
pub mod projecting_event_store;
pub mod projection;
pub mod query;
pub mod query_handler;
pub mod query_validator;
pub mod server_log;
pub mod sessions;
pub mod transactions;
pub mod validation_behaviour;
pub mod world_ranking_countries;
pub mod world_ranking_lists;
pub mod world_ranking_players;
