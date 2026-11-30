//! The flag a tournament flies: known by its name, and shown by the image at its relative
//! path.
//!
//! Which flags there are is not for this to say; it says only what a flag's name and path
//! must be. Two flags are the same flag when their names are, since the path says where a
//! flag is kept rather than which flag it is.

use std::fmt;

use crate::common::trim::trim;
use crate::common::unicode::case::lowercase;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// What a flag's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagField {
    /// The name.
    Name,
    /// The path of the image.
    RelativePath,
}

impl Field for FlagField {
    fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::RelativePath => "relativePath",
        }
    }
}

/// Every rule a flag can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagCode {
    /// There is no name.
    Missing,
    /// The name is not made of lower-case letters alone.
    NotLetters,
    /// There is no path.
    PathMissing,
    /// The path leaves the folder of images.
    PathOutsideImages,
}

impl Code for FlagCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "Flag.Missing",
            Self::NotLetters => "Flag.NotLetters",
            Self::PathMissing => "Flag.PathMissing",
            Self::PathOutsideImages => "Flag.PathOutsideImages",
        }
    }
}

struct Candidate {
    name: String,
    relative_path: String,
}

// A browser takes a backslash in an address for a slash, so a path is split on either:
// "..\au.png" climbs out of the folder of images just as "../au.png" does.
fn segments_of(path: &str) -> impl Iterator<Item = &str> {
    path.split(['/', '\\'])
}

type FlagRule = FieldRule<Candidate, FlagField, FlagCode>;

static FLAGS: Validator<Candidate, FlagField, FlagCode> = Validator::new(
    &[
        FlagRule {
            field: FlagField::Name,
            code: FlagCode::Missing,
            is_broken_by: |candidate| candidate.name.is_empty(),
        },
        FlagRule {
            field: FlagField::Name,
            code: FlagCode::NotLetters,
            is_broken_by: |candidate| {
                !candidate.name.is_empty()
                    && !candidate.name.bytes().all(|b| b.is_ascii_lowercase())
            },
        },
        FlagRule {
            field: FlagField::RelativePath,
            code: FlagCode::PathMissing,
            is_broken_by: |candidate| candidate.relative_path.is_empty(),
        },
        FlagRule {
            // A path beginning at the root has an empty first segment, so one test refuses
            // both ways out of the folder.
            field: FlagField::RelativePath,
            code: FlagCode::PathOutsideImages,
            is_broken_by: |candidate| {
                !candidate.relative_path.is_empty()
                    && segments_of(&candidate.relative_path)
                        .enumerate()
                        .any(|(index, segment)| {
                            segment == ".." || (index == 0 && segment.is_empty())
                        })
            },
        },
    ],
    &[],
);

/// The flag a tournament flies.
#[derive(Debug, Clone)]
pub struct Flag {
    name: String,
    relative_path: String,
}

impl Flag {
    /// The flag named `name`, less any whitespace at either end and in lower case, whose
    /// image is at `relative_path` from the folder of images.
    ///
    /// "AU" and " au " are the name somebody meant, written a little differently, so they
    /// are made that name before it is asked of. The path is left as it is: it comes from
    /// where the image is kept, not from anybody's typing.
    ///
    /// # Errors
    ///
    /// The first rule it breaks.
    pub fn from(name: &str, relative_path: &str) -> Result<Self, ValidationError<FlagCode>> {
        let candidate = Candidate {
            name: lowercase(trim(name)),
            relative_path: relative_path.to_owned(),
        };
        FLAGS.ensure_valid(&candidate)?;
        Ok(Self {
            name: candidate.name,
            relative_path: candidate.relative_path,
        })
    }

    /// Where its image is, from the folder of images, as it was given.
    #[must_use]
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    /// Its name, which is how it is known.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl PartialEq for Flag {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Flag {}

impl fmt::Display for Flag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}
