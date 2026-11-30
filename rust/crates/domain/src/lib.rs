//! The domain of the site: what is kept, and nothing about how or where.
//!
//! No input or output and no waiting on either, so that what is here can be
//! carried out by anything and held to the same scenarios by all of it.

pub mod account_id;
pub mod accounts;
pub mod aggregate_root;
pub mod characters_in;
pub mod common;
pub mod events;
pub mod id;
pub(crate) mod numbers;
pub mod orders;
pub mod read_only_date;
pub mod tournaments;
pub mod trim;
pub(crate) mod unicode;
pub mod validation;
pub mod website;
pub mod without_html;
