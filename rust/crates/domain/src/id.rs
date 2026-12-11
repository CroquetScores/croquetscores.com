//! What a thing that lasts is known by.
//!
//! An id is written as the kind of thing, a slash, then a uuid in its plain
//! form. The kind is there so that an account's id can never be mistaken for a
//! tournament's, and the form is one that needs no quoting or escaping anywhere
//! it goes and compares as plain text.
//!
//! The uuid is random rather than drawn from the time. Nothing in the domain
//! reads a clock, and an id drawn from one would be the first thing that did.
//!
//! Each kind of id is a type of its own, so that the type says what a value
//! names. There is nothing that changes an id once it is made.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

/// What an id names, as it begins: the word before the slash.
pub trait IdKind {
    /// The kind, such as `account`.
    const KIND: &'static str;
}

/// Why a writing is not an id of its kind. Named by a code, as the old site
/// names the rule a writing breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError {
    /// It does not begin with the kind and a slash.
    WrongKind,
    /// It begins as it should and what follows is not a uuid in its plain form.
    Malformed,
}

impl IdError {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::WrongKind => "Id.WrongKind",
            Self::Malformed => "Id.Malformed",
        }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for IdError {}

/// Whether `written` is a uuid in its plain form: lowercase hex and hyphens in
/// the places they go, thirty-six characters. A copy in capitals would be a
/// different id from the one it was copied from, so it is refused and not
/// quietly lowercased. Which version of uuid it is is not asked.
#[must_use]
pub fn is_plain_uuid(written: &str) -> bool {
    written.len() == 36
        && written.bytes().enumerate().all(|(at, byte)| {
            if matches!(at, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                matches!(byte, b'0'..=b'9' | b'a'..=b'f')
            }
        })
}

/// The part of the writing `written` after its kind, for a place that has only
/// the text of an id, such as a row of a read model. Not checked: a writing
/// with no kind is answered whole.
#[must_use]
pub fn uuid_of(written: &str) -> &str {
    written.split_once('/').map_or(written, |(_, uuid)| uuid)
}

/// An id of the kind `K`.
pub struct Id<K: IdKind> {
    value: String,
    // Only the type of the kind is held, not a value of it, so that an id is
    // as easy to copy, compare and send as the text it is.
    kind: PhantomData<fn() -> K>,
}

impl<K: IdKind> Id<K> {
    /// The id of a new thing, unlike any minted before.
    #[must_use]
    pub fn mint() -> Self {
        let uuid = uuid::Uuid::new_v4().hyphenated().to_string();
        Self::of(format!("{}/{uuid}", K::KIND))
    }

    // Only within the domain, where an id of one kind stands for a thing of another, as a player of
    // a team stands in a test's games for a player of the competition.
    pub(crate) fn of(value: String) -> Self {
        Self {
            value,
            kind: PhantomData,
        }
    }

    /// The id as it is written.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The part of the id after its kind, which no other id has: how an address
    /// names a thing by its id, and the slug nothing else can be found at.
    #[must_use]
    pub fn uuid(&self) -> &str {
        uuid_of(&self.value)
    }
}

impl<K: IdKind> FromStr for Id<K> {
    type Err = IdError;

    /// The id written as `written`, once it is known to be an id of the kind.
    ///
    /// # Errors
    ///
    /// `Id.WrongKind` where it does not begin with the kind and a slash, and
    /// `Id.Malformed` where what follows is not a uuid in its plain form.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        let uuid = written
            .strip_prefix(K::KIND)
            .and_then(|rest| rest.strip_prefix('/'))
            .ok_or(IdError::WrongKind)?;
        if is_plain_uuid(uuid) {
            Ok(Self::of(written.to_owned()))
        } else {
            Err(IdError::Malformed)
        }
    }
}

// Written by hand, since a derive would ask the kind to be as cloneable and as
// comparable as the id is, which a kind that is only a name is not.
impl<K: IdKind> Clone for Id<K> {
    fn clone(&self) -> Self {
        Self::of(self.value.clone())
    }
}

impl<K: IdKind> PartialEq for Id<K> {
    /// Two ids are the same when they are written the same.
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<K: IdKind> Eq for Id<K> {}

impl<K: IdKind> Hash for Id<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl<K: IdKind> fmt::Debug for Id<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Id({})", self.value)
    }
}

impl<K: IdKind> fmt::Display for Id<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.value)
    }
}
