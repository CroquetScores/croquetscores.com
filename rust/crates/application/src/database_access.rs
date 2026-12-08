//! Whether the site may use its database, and when it is expected to again
//! (`file_database_access.feature`). Kept outside the database, since it is the one thing that must be
//! known when the database is not to be asked.

use std::fmt;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::Failure;

/// The most minutes a stretch of maintenance can be said to be expected for.
pub const MOST_MINUTES_OFF: u32 = 1440;

/// The most characters of the words a reader is told while access is off. They are put on every
/// page the site answers, so they are kept to what a sentence or two needs.
pub const MOST_WORDS: usize = 500;

/// Every reason a change to database access can be refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseAccessCode {
    /// The minutes are not from 1 to the most.
    MinutesOutOfRange,
    /// The minutes are not a whole number.
    MinutesNotWhole,
    /// The words for readers are longer than the most.
    WordsTooLong,
    /// The return was asked to be moved where access is on.
    NotOff,
    /// Access was asked to be turned off only where it is on, and it is off.
    AlreadyOff,
}

impl DatabaseAccessCode {
    /// The code, as the TypeScript site names it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MinutesOutOfRange => "DatabaseAccess.MinutesOutOfRange",
            Self::MinutesNotWhole => "DatabaseAccess.MinutesNotWhole",
            Self::WordsTooLong => "DatabaseAccess.WordsTooLong",
            Self::NotOff => "DatabaseAccess.NotOff",
            Self::AlreadyOff => "DatabaseAccess.AlreadyOff",
        }
    }
}

/// Database access was asked to be what it cannot be. Named by a code, because the code is the
/// contract, with a sentence beside it for whoever reads a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseAccessRefused {
    code: DatabaseAccessCode,
    message: String,
}

impl DatabaseAccessRefused {
    /// A refusal with `code`, for `message` to say.
    #[must_use]
    pub fn new(code: DatabaseAccessCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The code it was refused with.
    #[must_use]
    pub fn code(&self) -> DatabaseAccessCode {
        self.code
    }

    /// The sentence it was refused with.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for DatabaseAccessRefused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for DatabaseAccessRefused {}

/// Whether the site may use its database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseAccessState {
    /// It may.
    On,
    /// It may not, for a stretch of maintenance.
    Off {
        /// When access was turned off, which moving the return does not change.
        turned_off_at: ReadOnlyDate,
        /// When it is expected to be on again, as last said.
        expected_back_at: ReadOnlyDate,
        /// What a reader is told in place of the usual sentence that the site is down for
        /// maintenance, or none where the usual sentence is wanted.
        words: Option<String>,
    },
}

impl DatabaseAccessState {
    /// Whether access is off.
    #[must_use]
    pub fn is_off(&self) -> bool {
        matches!(self, Self::Off { .. })
    }
}

/// Where the switch is kept.
///
/// The minutes are taken as they were typed, a fraction included, so that a fraction is refused
/// for not being whole and not for being out of range, which would tell whoever typed it the wrong
/// thing to mend.
#[async_trait]
pub trait DatabaseAccess: Send + Sync + 'static {
    /// What it is now, read from where it is kept at most once in a second.
    async fn current(&self) -> DatabaseAccessState;

    /// Turns access off at `at`, expected back `minutes` from then, as the whole of what was said
    /// before is replaced, with `words` for readers where there are any.
    ///
    /// # Errors
    ///
    /// `DatabaseAccess.MinutesNotWhole`, `DatabaseAccess.MinutesOutOfRange` or
    /// `DatabaseAccess.WordsTooLong`, or where the switch could not be written.
    async fn turn_off(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure>;

    /// Turns access off as `turn_off` does, but only where it is on, which is decided in one step
    /// with the writing and not by asking first: two that begin at once are not both let, and
    /// somebody else's maintenance is not replaced.
    ///
    /// # Errors
    ///
    /// As `turn_off`, and `DatabaseAccess.AlreadyOff` where it is off.
    async fn turn_off_if_on(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure>;

    /// Moves the expected return to `minutes` from `at`, keeping when access was turned off. The
    /// words are kept as they were where `words` is none, and replaced where it is given, with none
    /// where it is empty.
    ///
    /// # Errors
    ///
    /// As `turn_off`, and `DatabaseAccess.NotOff` where access is on, since there is no return to
    /// move.
    async fn move_return(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure>;

    /// Turns access on, which is so already if it was not off.
    ///
    /// # Errors
    ///
    /// Where the switch could not be written.
    async fn turn_on(&self) -> Result<(), Failure>;
}
