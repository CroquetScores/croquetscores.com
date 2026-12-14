//! A request waited for a connection to the database and was given none, because every one was
//! in use.
//!
//! The database is there, and answering: the site has more asked of it than it holds connections
//! for. It is said apart from `Database.Unreachable` so that the reader is told to try again
//! shortly and the administrator is not told the database is down, as `DatabaseBusy.ts` says it
//! apart in the TypeScript site's application. Every refusal in the Rust port is the one
//! `Refused`, told apart by its code, so this is the code, kept here where the infrastructure that
//! refuses with it and the web tier that answers it (errors.rs) can both name it.
//!
//! The refusal carries how the pool stood, as its cause, which is what tells whoever reads the log
//! whether the limit is too low or something is holding connections. A cause rather than a type of
//! refusal of its own, since every refusal is the one `Refused`, and the cause is the one place a
//! refusal holds anything besides its code and its message.

use std::error::Error;
use std::fmt;

/// The code of a refusal that says every connection to the database was in use.
pub const DATABASE_BUSY: &str = "Database.Busy";

/// How the pool of connections stood when a request gave up waiting for one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolStanding {
    /// How many connections the pool holds, in use or not.
    pub connections: u32,
    /// How many of them are free.
    pub free: u32,
    /// How many other requests are waiting for one.
    pub waiting: u32,
}

impl fmt::Display for PoolStanding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The pool held {} connections, {} of them free, with {} other requests waiting.",
            self.connections, self.free, self.waiting
        )
    }
}

impl Error for PoolStanding {}
