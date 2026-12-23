//! The web tier of the site: what a reader is shown, and what is made of what a reader sends.
//! The outermost layer, so nothing of the domain, the application or the infrastructure names
//! anything here.

pub mod admin_page;
pub mod alerts;
pub mod api;
pub mod auth;
pub mod discovery;
pub mod email;
pub mod help;
pub mod languages;
pub mod page;
pub mod programs;
pub mod public;
pub mod readers;
pub mod requests;
pub mod serving;
pub mod test_control;
pub mod whats_new;
pub mod writing;
