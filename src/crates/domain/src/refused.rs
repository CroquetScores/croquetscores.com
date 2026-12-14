//! Something that will not be done, named by a code.
//!
//! Whatever will not do what it was asked says so by a refusal: an account asked to sign in when
//! it is forgotten, a handler sent a link that has been spent. Every refusal is the one type, so
//! that none can say its code, its message or its cause differently from the rest. The code is
//! the contract, since it is what whoever asked decides by and what a page turns into words; the
//! message is only for whoever reads the log.

use std::error::Error;
use std::fmt;

/// A refusal: the code that says what was refused, the message that says why for the log, and
/// the failure that caused it, where there was one.
#[derive(Debug)]
pub struct Refused {
    code: &'static str,
    message: String,
    cause: Option<Box<dyn Error + Send + Sync>>,
}

impl Refused {
    /// Refused with `code`, for `message`, with no cause: nothing else failed.
    #[must_use]
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            cause: None,
        }
    }

    /// Refused with `code`, for `message`, because `cause` failed. The log can then say both.
    #[must_use]
    pub fn because(
        code: &'static str,
        message: impl Into<String>,
        cause: impl Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            cause: Some(Box::new(cause)),
        }
    }

    /// The code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The message, for whoever reads the log.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for Refused {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}
