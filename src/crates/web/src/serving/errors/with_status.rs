//! What a failed request is answered with, in `serving/errors.rs`: a failure that says the status
//! it is answered with.

use axum::http::StatusCode;
use std::fmt;

/// A failure whose status was chosen by whatever failed, which knew what it was, with a message
/// written to be read by a program. The API passes both on.
#[derive(Debug)]
pub struct WithStatus {
    pub(super) status: StatusCode,
    pub(super) code: Option<&'static str>,
    pub(super) reason: Option<&'static str>,
    pub(super) message: String,
    pub(super) logged_as_information: bool,
}

impl WithStatus {
    /// A failure answered with `status`, saying `message`.
    #[must_use]
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            code: None,
            reason: None,
            message: message.into(),
            logged_as_information: false,
        }
    }

    /// The same, with a code for the API to name it by.
    #[must_use]
    pub fn coded(mut self, code: &'static str) -> Self {
        self.code = Some(code);
        self
    }

    /// The same, with why it failed, by code, for the log alone: what the caller is sent says
    /// nothing of it. For a failure the caller is told the same about whatever its reason, as a
    /// way back from Google is, where whoever reads the log needs to tell the reasons apart.
    #[must_use]
    pub fn because(mut self, reason: &'static str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// The same, logged as information and not as a warning: for a route that knows the failure
    /// is usually a program scanning the site and nothing to look at, as Google's way back with
    /// no cookie is.
    #[must_use]
    pub fn logged_as_information(mut self) -> Self {
        self.logged_as_information = true;
        self
    }
}

impl fmt::Display for WithStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for WithStatus {}
