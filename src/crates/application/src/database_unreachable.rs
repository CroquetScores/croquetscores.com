//! The database could not be reached, or was lost while it was being used.
//!
//! It is neither the caller's mistake nor a mistake in how the site was put together, which is
//! why it is not left to be told apart from them by what the driver happened to fail with:
//! whatever answers the caller says "unavailable, try again later" for this, and for nothing
//! else. Every refusal in the Rust port is the one `Refused`, told apart by its code, so this is
//! the code, kept here where the infrastructure that refuses with it and the web tier that
//! answers it can both name it, as `DatabaseUnreachable.ts` is kept in the TypeScript site's
//! application.

/// The code of a refusal that says the database could not be reached.
pub const DATABASE_UNREACHABLE: &str = "Database.Unreachable";
