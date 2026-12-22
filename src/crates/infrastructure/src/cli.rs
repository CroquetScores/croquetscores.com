//! The scripts an administrator runs, each the work of a program in `src/bin` of this crate or of the web
//! crate, which does no more than start it. What they share is in `maintenance`.

pub mod backup;
pub mod database_access;
pub mod deploy;
pub mod export_tournaments;
pub mod postgres_container;
pub mod rebuild_read_models;
pub mod restore;
pub mod ssh;
pub mod summarise_log;
pub mod tournaments_added;
