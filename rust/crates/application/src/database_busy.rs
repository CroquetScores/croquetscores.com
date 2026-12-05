//! A request waited for a connection to the database and was given none, because every one was
//! in use.
//!
//! The database is there, and answering: the site has more asked of it than it holds connections
//! for. It is said apart from `Database.Unreachable` so that the reader is told to try again
//! shortly and the administrator is not told the database is down, as `DatabaseBusy.ts` says it
//! apart in the TypeScript site's application. Every refusal in the Rust port is the one
//! `Refused`, told apart by its code, so this is the code, kept here where the infrastructure that
//! is to refuse with it and the web tier that answers it (errors.rs) can both name it.

/// The code of a refusal that says every connection to the database was in use.
pub const DATABASE_BUSY: &str = "Database.Busy";
