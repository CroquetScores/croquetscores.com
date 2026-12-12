//! What a key's maker calls it, such as the app it is for.
//!
//! Between 1 and 60 characters, counted as a reader counts them, kept as it was typed, less the
//! whitespace at its ends as the old site takes it off. Only the length is asked, as of a name:
//! a label is whatever its maker finds useful to tell their keys apart by, and a rule about its
//! shape would turn somebody away for a reason they cannot see.

use std::fmt;

use crate::text::{characters_in, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

const MOST_CHARACTERS: usize = 60;

/// The one thing a key's label is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyLabelField {
    /// The name.
    Label,
}

impl Field for ApiKeyLabelField {
    fn name(self) -> &'static str {
        "label"
    }
}

/// Every rule a key's label can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyLabelCode {
    /// There is no name.
    Missing,
    /// It is longer than 60 characters.
    TooLong,
}

impl Code for ApiKeyLabelCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "ApiKeyLabel.Missing",
            Self::TooLong => "ApiKeyLabel.TooLong",
        }
    }
}

type LabelRule = FieldRule<String, ApiKeyLabelField, ApiKeyLabelCode>;

static LABELS: Validator<String, ApiKeyLabelField, ApiKeyLabelCode> = Validator::new(
    &[
        LabelRule {
            field: ApiKeyLabelField::Label,
            code: ApiKeyLabelCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        LabelRule {
            field: ApiKeyLabelField::Label,
            code: ApiKeyLabelCode::TooLong,
            is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
        },
    ],
    &[],
);

/// What a key's maker calls it.
///
/// Its `Debug` leaves the label out, since it is what forgetting an account rewrites as the
/// person's own.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ApiKeyLabel {
    given: String,
}

impl ApiKeyLabel {
    /// `given` with its ends trimmed.
    ///
    /// Trimmed before its length is counted, so that the length is the name's and not
    /// the spaces typed around it.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `ApiKeyLabel.Missing` or `ApiKeyLabel.TooLong`.
    pub fn new(given: &str) -> Result<Self, ValidationError<ApiKeyLabelCode>> {
        let given = trim(given).to_owned();
        LABELS.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// As it was given, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for ApiKeyLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}

impl fmt::Debug for ApiKeyLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApiKeyLabel")
            .finish_non_exhaustive()
    }
}
