//! Where the application says something went wrong that somebody has to put right, and that is not
//! a reader's mistake: it goes to the server's log, at the severity of an error, for whoever reads
//! it. What writes it is the server's logger, which is not the application's.

use serde_json::Value;

/// Where an error is said.
pub trait ErrorLog: Send + Sync + 'static {
    /// Says `message`, with `details` for whoever reads the log to look into it by.
    fn error(&self, message: &str, details: &Value);
}
