//! The application of the site: what it is asked to do, and what hands each ask to the one thing
//! that deals with it. Nothing here reads a clock, a database or a request from the web, so what is
//! here is carried out the same whatever is in front of it.

pub mod aggregate_repository;
pub mod mediator;
pub mod moments;
pub mod operations;
pub mod ports;
pub mod projecting_event_store;
