//! A region of a country a tournament is played in: known by its code within its country,
//! and shown by its name.
//!
//! It says nothing of which country it is in, since which regions a country has is the
//! country's to say, and two countries can each have a region with the same code.

use std::fmt;

use unicode_normalization::UnicodeNormalization;

use crate::common::trim::trim;
use crate::common::unicode::case::lowercase;
use crate::common::unicode::letter_or_decimal_digit::is_letter_or_decimal_digit;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// What a region's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionField {
    /// The code.
    Code,
    /// The name.
    Name,
}

impl Field for RegionField {
    fn name(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Name => "name",
        }
    }
}

/// Every rule a region can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionCode {
    /// There is no code.
    CodeMissing,
    /// The code is not made of letters and digits.
    NotLettersOrDigits,
    /// There is no name.
    NameMissing,
}

impl Code for RegionCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::CodeMissing => "Region.CodeMissing",
            Self::NotLettersOrDigits => "Region.NotLettersOrDigits",
            Self::NameMissing => "Region.NameMissing",
        }
    }
}

struct Candidate {
    code: String,
    name: String,
}

type RegionRule = FieldRule<Candidate, RegionField, RegionCode>;

// Letters of any alphabet, since the old site made its codes from the regions' own names,
// "cór" and "únlr" among them.
static REGIONS: Validator<Candidate, RegionField, RegionCode> = Validator::new(
    &[
        RegionRule {
            field: RegionField::Code,
            code: RegionCode::CodeMissing,
            is_broken_by: |candidate| candidate.code.is_empty(),
        },
        RegionRule {
            field: RegionField::Code,
            code: RegionCode::NotLettersOrDigits,
            is_broken_by: |candidate| {
                !candidate.code.is_empty()
                    && !candidate.code.chars().all(is_letter_or_decimal_digit)
            },
        },
        RegionRule {
            field: RegionField::Name,
            code: RegionCode::NameMissing,
            is_broken_by: |candidate| candidate.name.is_empty(),
        },
    ],
    &[],
);

/// `code` as the region code somebody meant: without whitespace at either end, with any
/// accent typed after its letter joined to it, and in lower case. So a country finds a
/// region by a code written the way the region keeps it.
#[must_use]
pub fn as_region_code(code: &str) -> String {
    lowercase(&trim(code).nfc().collect::<String>())
}

/// A region of a country.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    code: String,
    name: String,
}

impl Region {
    /// The region coded `code`, taken as the code that was meant, and called `name` less
    /// any whitespace at either end.
    ///
    /// # Errors
    ///
    /// The first rule it breaks.
    pub fn from(code: &str, name: &str) -> Result<Self, ValidationError<RegionCode>> {
        let candidate = Candidate {
            code: as_region_code(code),
            name: trim(name).to_owned(),
        };
        REGIONS.ensure_valid(&candidate)?;
        Ok(Self {
            code: candidate.code,
            name: candidate.name,
        })
    }

    /// How it is known within its country: the code the old site gave it.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// What a reader calls it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Region {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}
