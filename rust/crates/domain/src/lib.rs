//! The domain of the site: what is kept, and nothing about how or where.
//!
//! No input or output and no waiting on either, so that what is here can be
//! carried out by anything and held to the same scenarios by all of it.

#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

pub mod accounts;
pub mod aggregate_root;
pub mod events;
pub mod id;
pub mod read_only_date;
pub mod refused;
pub mod text;
pub mod tournaments;
pub mod validation;
