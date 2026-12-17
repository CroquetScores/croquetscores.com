//! What a comment says.
//!
//! A comment in a commentary is written in Markdown, so that a writer can make a word
//! bold, start a list or link to a result without knowing anything of HTML. It is
//! kept as it was typed, HTML and all: a comment is drawn with HTML turned off, so
//! HTML typed in it is shown as the characters it is and runs nothing, whoever reads
//! it. Taking the tags out as it was kept was tried once, and given up.
//!
//! A comment is between 1 and 100,000 characters, counted as a reader counts them.
//! Most are a few lines, but the sites the import came from kept whole reports of
//! a day's play, and they are brought over as they were written.
//!
//! Whitespace at either end is taken off, so that a comment of nothing but spaces
//! is missing. Whitespace within it is kept as it was written, since a line break
//! or an indent can be Markdown.

use std::fmt;

use crate::text::{characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// The most characters a comment may have, counted as a reader counts them.
pub const MOST_CHARACTERS: usize = 100_000;

/// The one thing a comment is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentTextField {
    /// What the comment says.
    Text,
}

impl Field for CommentTextField {
    fn name(self) -> &'static str {
        "text"
    }
}

/// Every rule what a comment says can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentTextCode {
    /// It says nothing.
    Missing,
    /// It is longer than 100,000 characters.
    TooLong,
}

impl Code for CommentTextCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "CommentText.Missing",
            Self::TooLong => "CommentText.TooLong",
        }
    }
}

type TextRule = FieldRule<String, CommentTextField, CommentTextCode>;

static TEXTS: Validator<String, CommentTextField, CommentTextCode> = Validator::new(
    &[
        TextRule {
            field: CommentTextField::Text,
            code: CommentTextCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        TextRule {
            field: CommentTextField::Text,
            code: CommentTextCode::TooLong,
            // Counting characters as a reader counts them takes a while over a text near
            // the limit, and no text holds more characters than it has bytes, so only
            // one longer than the limit in bytes is counted.
            is_broken_by: |given| {
                given.len() > MOST_CHARACTERS && characters_in(given) > MOST_CHARACTERS
            },
        },
    ],
    &[],
);

/// What a comment says.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommentText {
    given: String,
}

impl CommentText {
    /// What `typed` says with its ends trimmed.
    ///
    /// Only the ends are trimmed: a line break or an indent within it can be Markdown.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `CommentText.Missing` or `CommentText.TooLong`.
    pub fn new(typed: &str) -> Result<Self, ValidationError<CommentTextCode>> {
        let given = trim(typed).to_owned();
        TEXTS.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// The text as it was typed, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for CommentText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}
