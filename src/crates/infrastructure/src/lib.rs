//! What the application asks for and the world supplies: where events are kept, and the unit of
//! work they are kept inside. Nothing here is named by the domain or the application, which only
//! name what they ask for.

pub mod build_version;
pub mod cli;
pub mod config;
pub mod database;
pub mod email;
pub mod events;
pub mod keys;
pub mod logs;
pub mod maintenance;
pub mod outside;
pub mod passwords;
pub mod postgres;
pub mod read_models;
pub mod world_rankings;
