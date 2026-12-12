//! An email address an account can be reached at, and found by.
//!
//! It is kept as it was given, trimmed, for writing to. It is compared in lower case,
//! so that Someone@Example.com and someone@example.com are one address, as mail systems
//! treat them in practice, and in one way of writing each letter, so that an é typed as
//! one character and one typed as an e with its accent after it are one address too.
//!
//! It is checked by what an address must have rather than by a pattern: each rule is one
//! thing a reader can be told they got wrong.

use std::fmt;
use std::hash::{Hash, Hasher};

use unicode_normalization::UnicodeNormalization;

use crate::text::unicode::case::lowercase;
use crate::text::{is_whitespace, trim};
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

// The most any mail system will carry, in bytes of UTF-8, which is how mail systems
// count it. Counted in characters, an address of accented letters could pass here and
// be refused by every mail server it was sent to.
const MOST_BYTES: usize = 254;

fn ats(given: &str) -> usize {
    given.matches('@').count()
}

// Only asked of an address with exactly one @, so that each rule is about one thing: an
// address with none or two is refused for that, and not also for having no domain.
fn domain_of(given: &str) -> Option<&str> {
    (ats(given) == 1).then(|| &given[given.find('@').map_or(0, |at| at + 1)..])
}

/// The one thing an address is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailAddressField {
    /// The address.
    Address,
}

impl Field for EmailAddressField {
    fn name(self) -> &'static str {
        "address"
    }
}

/// Every rule an email address can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailAddressCode {
    /// There is no address.
    Missing,
    /// There is no @ in it.
    NoAt,
    /// There is more than one @ in it.
    MoreThanOneAt,
    /// It begins with the @.
    NothingBeforeAt,
    /// What follows the @ is not a domain with a dot in it.
    NoDomain,
    /// There is whitespace within it.
    HasSpaces,
    /// It is longer than 254 bytes.
    TooLong,
}

impl Code for EmailAddressCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "EmailAddress.Missing",
            Self::NoAt => "EmailAddress.NoAt",
            Self::MoreThanOneAt => "EmailAddress.MoreThanOneAt",
            Self::NothingBeforeAt => "EmailAddress.NothingBeforeAt",
            Self::NoDomain => "EmailAddress.NoDomain",
            Self::HasSpaces => "EmailAddress.HasSpaces",
            Self::TooLong => "EmailAddress.TooLong",
        }
    }
}

type AddressRule = FieldRule<String, EmailAddressField, EmailAddressCode>;

static ADDRESSES: Validator<String, EmailAddressField, EmailAddressCode> = Validator::new(
    &[
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::Missing,
            is_broken_by: |given| given.is_empty(),
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::NoAt,
            is_broken_by: |given| !given.is_empty() && ats(given) == 0,
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::MoreThanOneAt,
            is_broken_by: |given| ats(given) > 1,
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::NothingBeforeAt,
            is_broken_by: |given| ats(given) == 1 && given.starts_with('@'),
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::NoDomain,
            is_broken_by: |given| {
                domain_of(given).is_some_and(|domain| {
                    domain.split('.').count() < 2 || domain.split('.').any(str::is_empty)
                })
            },
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::HasSpaces,
            // As the old site's \s, which is the whitespace it trims too.
            is_broken_by: |given| given.chars().any(is_whitespace),
        },
        AddressRule {
            field: EmailAddressField::Address,
            code: EmailAddressCode::TooLong,
            is_broken_by: |given| given.len() > MOST_BYTES,
        },
    ],
    &[],
);

/// An email address an account can be reached at, and found by.
///
/// Its `Debug` leaves the address out, since it is the person's own, and whatever holds one
/// is then written out without it.
#[derive(Clone)]
pub struct EmailAddress {
    given: String,
}

impl EmailAddress {
    /// `given` with its ends trimmed.
    ///
    /// A space around an address is nobody's meaning, so it is taken off before the
    /// rules are asked, and a space is refused only where it stays.
    ///
    /// # Errors
    ///
    /// The first rule it breaks, in the order of `EmailAddressCode`.
    pub fn new(given: &str) -> Result<Self, ValidationError<EmailAddressCode>> {
        let given = trim(given).to_owned();
        ADDRESSES.ensure_valid(&given)?;
        Ok(Self { given })
    }

    /// The address in the one form it is compared, and found, in.
    ///
    /// Composed after it is lowered, not before, since lowering can itself leave a
    /// letter written as two code points, and that has to be composed too.
    #[must_use]
    pub fn comparable(&self) -> String {
        lowercase(&self.given).nfc().collect()
    }

    /// The address as it was given, less the whitespace at its ends, which is how it is
    /// written to.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}

/// Two addresses are the same when they differ, if at all, only in case or in how an
/// accented letter was typed: when their comparable forms are one.
impl PartialEq for EmailAddress {
    fn eq(&self, other: &Self) -> bool {
        self.comparable() == other.comparable()
    }
}

impl Eq for EmailAddress {}

impl Hash for EmailAddress {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.comparable().hash(state);
    }
}

impl fmt::Display for EmailAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.given)
    }
}

impl fmt::Debug for EmailAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EmailAddress")
            .finish_non_exhaustive()
    }
}
