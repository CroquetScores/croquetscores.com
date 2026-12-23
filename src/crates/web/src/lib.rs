//! The web tier of the site: what a reader is shown, and what is made of what a reader sends.
//! The outermost layer, so nothing of the domain, the application or the infrastructure names
//! anything here.

pub mod admin_page;
pub mod advantage_golf_croquet;
pub mod alerts;
pub mod api;
pub mod assets;
pub mod auth;
pub mod discovery;
pub mod email;
pub mod errors;
pub mod help;
pub mod language;
pub mod languages;
pub mod maintenance;
pub mod page;
pub mod public;
pub mod readers;
pub mod requests;
pub mod route_check;
pub mod server;
pub mod site;
pub mod test_control;
pub mod test_locale;
pub mod whats_new;
pub mod writing;
