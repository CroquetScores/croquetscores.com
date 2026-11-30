//! What a manager's note says.
//!
//! A note a tournament's managers write has a description beneath its title, written
//! in Markdown, so that a manager can make a word bold, start a list or link to the
//! draw without knowing anything of HTML. It is kept as it was typed, HTML and all:
//! a note is drawn with HTML turned off, so HTML typed in it is shown as the
//! characters it is and runs nothing, whoever reads it.
//!
//! A description is optional, so a description of nothing is no description and not
//! a mistake. It is at most 750,000 characters, counted as a reader counts them:
//! far more than a note of the day's news needs, and meant to be, so that a manager
//! may paste in the whole of a tournament's conditions of play. The limit is there
//! so that a note has an end, not to keep it short.
//!
//! Whitespace at either end is taken off as the old site takes it off. Whitespace
//! within it is kept as it was written, since a line break or an indent can be
//! Markdown.

use std::fmt;

use crate::common::characters_in::characters_in;
use crate::common::trim::trim;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

// Room for a tournament's whole conditions of play, pasted in.
const MOST_CHARACTERS: usize = 750_000;

/// The one thing a description is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerNoteDescriptionField {
    /// The description.
    Description,
}

impl Field for ManagerNoteDescriptionField {
    fn name(self) -> &'static str {
        "description"
    }
}

/// Every rule a manager's note's description can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerNoteDescriptionCode {
    /// It is longer than 750,000 characters.
    TooLong,
}

impl Code for ManagerNoteDescriptionCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::TooLong => "ManagerNoteDescription.TooLong",
        }
    }
}

type DescriptionRule = FieldRule<String, ManagerNoteDescriptionField, ManagerNoteDescriptionCode>;

static DESCRIPTIONS: Validator<String, ManagerNoteDescriptionField, ManagerNoteDescriptionCode> =
    Validator::new(
        &[DescriptionRule {
            field: ManagerNoteDescriptionField::Description,
            code: ManagerNoteDescriptionCode::TooLong,
            // Counting characters as a reader counts them takes a while over a text near
            // the limit, and no text holds more characters than it has bytes, so only
            // one longer than the limit in bytes is counted.
            is_broken_by: |given| {
                given.len() > MOST_CHARACTERS && characters_in(given) > MOST_CHARACTERS
            },
        }],
        &[],
    );

/// What a manager's note says beneath its title.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ManagerNoteDescription {
    given: String,
}

impl ManagerNoteDescription {
    /// What `typed` says with its ends trimmed, or nothing when that leaves nothing:
    /// a description is optional, so there being none is not a mistake.
    ///
    /// Only the ends are trimmed: a line break or an indent within it can be
    /// Markdown.
    ///
    /// # Errors
    ///
    /// `ManagerNoteDescription.TooLong` where it is more than 750,000 characters.
    pub fn from(typed: &str) -> Result<Option<Self>, ValidationError<ManagerNoteDescriptionCode>> {
        let given = trim(typed).to_owned();
        DESCRIPTIONS.ensure_valid(&given)?;
        Ok((!given.is_empty()).then_some(Self { given }))
    }

    /// The description as it was typed, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for ManagerNoteDescription {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
