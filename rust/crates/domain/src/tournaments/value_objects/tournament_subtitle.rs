//! The subtitle a tournament has: Markdown, kept as it was written, with every piece of HTML
//! and every "javascript:" and "vbscript:" taken out.
//!
//! The HTML is taken out when the subtitle is made rather than when it is shown, so that no page
//! can forget to, and nothing kept is ever something a page must not show.
//!
//! What is taken out is said in `without_html.rs`, which a subtitle is not the only thing to want.

use crate::text::{characters_in, trim, without_html_or_scripts};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};
use std::fmt;

const MOST_CHARACTERS: usize = 2000;

/// The one thing a subtitle is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentSubtitleField {
    /// The subtitle.
    Subtitle,
}

impl Field for TournamentSubtitleField {
    fn name(self) -> &'static str {
        "subtitle"
    }
}

/// Every rule a subtitle can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentSubtitleCode {
    /// It is longer than 2,000 characters.
    TooLong,
}

impl Code for TournamentSubtitleCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::TooLong => "TournamentSubtitle.TooLong",
        }
    }
}

type SubtitleRule = FieldRule<String, TournamentSubtitleField, TournamentSubtitleCode>;

static SUBTITLES: Validator<String, TournamentSubtitleField, TournamentSubtitleCode> =
    Validator::new(
        &[SubtitleRule {
            field: TournamentSubtitleField::Subtitle,
            code: TournamentSubtitleCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        }],
        &[],
    );

/// The subtitle a tournament has.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TournamentSubtitle {
    markdown: String,
}

impl TournamentSubtitle {
    /// The subtitle `text` makes once its HTML, its scripts and the whitespace at either end are
    /// taken out, or nothing when that leaves nothing: a subtitle is optional, so there being none
    /// is not a mistake.
    ///
    /// # Errors
    ///
    /// `TournamentSubtitle.TooLong` where `text` is more than 2,000 characters.
    ///
    /// # Panics
    ///
    /// Never in practice: the patterns text is cleaned of are patterns.
    pub fn new(text: &str) -> Result<Option<Self>, ValidationError<TournamentSubtitleCode>> {
        // Measured before anything is taken out, so that a subtitle too long is refused without
        // first paying for cleaning it up.
        let trimmed = trim(text).to_owned();
        SUBTITLES.ensure_valid(&trimmed)?;
        let markdown = trim(&without_html_or_scripts(&trimmed)).to_owned();
        Ok((!markdown.is_empty()).then_some(Self { markdown }))
    }

    /// The subtitle, in Markdown.
    #[must_use]
    pub fn markdown(&self) -> &str {
        &self.markdown
    }
}

impl fmt::Display for TournamentSubtitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.markdown)
    }
}
