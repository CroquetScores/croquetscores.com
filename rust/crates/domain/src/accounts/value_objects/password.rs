//! A password, held only long enough to be checked and hashed.
//!
//! It is never kept, logged or handed back. What is asked of it follows NIST's advice
//! with a longer minimum: at least 12 characters, counted as a reader counts them, and
//! no rules about which kinds of character it must have, since those make passwords
//! harder to remember without making them harder to guess. Whether it is among the
//! passwords known to have been breached is asked of an outside service, where the
//! password is used.
//!
//! Whitespace at either end is taken off as the old site takes it off, so that a
//! password reaching a hasher any way but a form is the same password.

use std::fmt;

use serde::{Serialize, Serializer};

use crate::common::characters_in::characters_in;
use crate::common::trim::trim;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

// NIST asks for at least 8, and 15 where a password is all there is. The site asks for
// more than NIST's least.
const FEWEST_CHARACTERS: usize = 12;

const HIDDEN: &str = "[password]";

/// The one thing a password is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordField {
    /// The password.
    Password,
}

impl Field for PasswordField {
    fn name(self) -> &'static str {
        "password"
    }
}

/// Every rule a password can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordCode {
    /// There is no password.
    Missing,
    /// It is shorter than 12 characters.
    TooShort,
}

impl Code for PasswordCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "Password.Missing",
            Self::TooShort => "Password.TooShort",
        }
    }
}

type PasswordRule = FieldRule<String, PasswordField, PasswordCode>;

static PASSWORDS: Validator<String, PasswordField, PasswordCode> = Validator::new(
    &[
        PasswordRule {
            field: PasswordField::Password,
            code: PasswordCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        PasswordRule {
            field: PasswordField::Password,
            code: PasswordCode::TooShort,
            is_broken_by: |given| !given.is_empty() && characters_in(given) < FEWEST_CHARACTERS,
        },
    ],
    &[],
);

/// A password, held only long enough to be checked and hashed.
///
/// Anything that writes it out, a log line, an error's message, JSON sent somewhere,
/// gets a placeholder and not the password, so that a password passed to something that
/// writes its arguments down is not written down with them. Its words are handed out
/// only by [`Password::reveal`], asked for by name, which is where a hasher asks.
///
/// It is not compared or copied: it is checked against a hash and let go, and a second
/// copy of it is another place for it to linger.
pub struct Password {
    given: String,
}

impl Password {
    /// `given` with its ends trimmed.
    ///
    /// Every form trims a password as it is typed. It is trimmed again so that one
    /// reaching a hasher any other way is the same password, and not one a reader could
    /// never type again.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, `Password.Missing` or `Password.TooShort`; the refusal
    /// names the rule and never the password.
    pub fn from(given: &str) -> Result<Self, ValidationError<PasswordCode>> {
        let given = trim(given).to_owned();
        PASSWORDS.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// The password itself, for hashing or checking against a hash.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.given
    }
}

impl fmt::Display for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(HIDDEN)
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(HIDDEN)
    }
}

impl Serialize for Password {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(HIDDEN)
    }
}
