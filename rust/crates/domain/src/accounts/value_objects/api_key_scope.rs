//! What a key may do: whether it only reads, or reads and writes.
//!
//! Its scope is kept in an event by a spelling of its own, and once kept is spelled that way for
//! good, since a stream written years ago has to be read back as it was written. It is read from
//! what was kept exactly as it is written, in the same case and the same words.

use std::str::FromStr;

use crate::validation::{Code, ValidationError};

/// Every rule a key's scope can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyScopeCode {
    /// It is neither of the two there are.
    Unknown,
}

impl Code for ApiKeyScopeCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "ApiKeyScope.Unknown",
        }
    }
}

/// Whether a key only reads, or reads and writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiKeyScope {
    /// It may read and nothing else.
    Read,
    /// It may read and write.
    ReadAndWrite,
}

impl ApiKeyScope {
    /// Every scope there is.
    pub const ALL: [Self; 2] = [Self::Read, Self::ReadAndWrite];

    /// Every key may read.
    #[must_use]
    pub fn may_read(self) -> bool {
        true
    }

    /// Whether it may write.
    #[must_use]
    pub fn may_write(self) -> bool {
        self == Self::ReadAndWrite
    }

    /// How it is spelled where it is kept.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadAndWrite => "read-and-write",
        }
    }
}

impl FromStr for ApiKeyScope {
    type Err = ValidationError<ApiKeyScopeCode>;

    /// The scope written as `written`: found among the scopes there are by how each is spelled,
    /// which is the one place that says what a scope is.
    ///
    /// # Errors
    ///
    /// `ApiKeyScope.Unknown` where it is none.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|scope| scope.code() == written)
            .ok_or_else(|| ValidationError::of(ApiKeyScopeCode::Unknown))
    }
}
