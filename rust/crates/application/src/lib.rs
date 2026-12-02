//! The application of the site: what it is asked to do, and what hands each ask to the one thing
//! that deals with it. Nothing here reads a clock, a database or a request from the web, so what is
//! here is carried out the same whatever is in front of it.

pub mod aggregate_repository;
pub mod behaviour;
pub mod breached_passwords;
pub mod broken_rule;
pub mod command;
pub mod command_handler;
pub mod command_validator;
pub mod event_store;
pub mod failure;
pub mod handled_requests;
pub mod mediator;
pub mod password_hasher;
pub mod projecting_event_store;
pub mod projection;
pub mod query;
pub mod query_handler;
pub mod query_validator;
pub mod validation_behaviour;
