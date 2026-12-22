//! What writes an email from its kind and what fills it, in the language it is to be written in.

use std::collections::BTreeMap;

use crate::mediator::failure::Failure;

/// What an email is written from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailToWrite {
    /// Its kind, such as `Email.ConfirmAddress`.
    pub kind: String,
    /// The language to write it in.
    pub language: String,
    /// The host of the website it is written from.
    pub website: String,
    /// What fills its gaps, by name.
    pub fill: BTreeMap<String, String>,
}

/// An email, written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenEmail {
    /// Its subject.
    pub subject: String,
    /// Its body.
    pub body: String,
}

/// What writes emails.
pub trait EmailWriter: Send + Sync + 'static {
    /// `email`, written.
    ///
    /// # Errors
    ///
    /// A kind it does not know how to write, or a gap with nothing to fill it.
    fn write(&self, email: &EmailToWrite) -> Result<WrittenEmail, Failure>;
}
