//! The web tier of the site: what a reader is shown, and what is made of what a reader sends.
//! The outermost layer, so nothing of the domain, the application or the infrastructure names
//! anything here.

pub mod account_menu;
pub mod address_to_log;
pub mod advantage_golf_croquet;
pub mod api;
pub mod assets;
mod cookies;
pub mod country_order;
pub mod cross_site;
pub mod database_outage;
pub mod dialog;
pub mod email_queue_sending;
pub mod email_writer;
pub mod error_report;
pub mod errors;
pub mod escape;
pub mod form;
pub mod handicap_shown;
pub mod help_pages;
pub mod help_pages_to_search;
pub mod help_search_configurations;
pub mod help_synonyms;
pub mod language;
pub mod languages;
pub mod layout;
pub mod maintenance;
pub mod markdown;
pub mod page_limit;
pub mod public;
pub mod reader;
pub mod reader_check;
pub mod request_body;
pub mod requested_at;
pub mod security_headers;
pub mod server;
pub mod site;
pub mod sitemap;
pub mod test_control;
pub mod test_control_event_store;
pub mod test_control_reader_check;
pub mod text_size_script;
pub mod theme;
pub mod trusted_proxy;
pub mod web_app_manifest;
pub mod whats_new;
