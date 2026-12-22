//! The flags there are, one for each image, found by name and kept in order of their
//! names.

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use super::flag::{Flag, FlagCode};
use super::flag_images::FLAG_IMAGES;
use crate::text::trim;
use crate::text::unicode::case::lowercase;
use crate::validation::{Code, ValidationError};

const IMAGE: &str = ".png";

/// Every rule a set of flags can break, besides those of each flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagsCode {
    /// Two images have one name.
    SameNameTwice,
}

impl Code for FlagsCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::SameNameTwice => "Flags.SameNameTwice",
        }
    }
}

/// Why a set of flags could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagsError {
    /// An image could not be a flag.
    Flag(ValidationError<FlagCode>),
    /// The set is wrong.
    Flags(ValidationError<FlagsCode>),
}

impl FlagsError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Flag(refusal) => refusal.code().as_str(),
            Self::Flags(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for FlagsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for FlagsError {}

/// The flags there are.
#[derive(Debug, Clone)]
pub struct Flags {
    by_name: HashMap<String, Flag>,
    in_order: Vec<String>,
}

impl Flags {
    /// A flag for each PNG among `relative_paths`, named for its file.
    ///
    /// # Errors
    ///
    /// The first image that cannot be a flag, or the first name two images share.
    pub fn new(relative_paths: &[&str]) -> Result<Self, FlagsError> {
        let mut by_name = HashMap::new();
        for path in relative_paths {
            if !path.ends_with(IMAGE) {
                continue;
            }
            let file = path.rfind('/').map_or(*path, |at| &path[at + 1..]);
            // Refused rather than passed over: a flag that silently went missing would be
            // found only by the tournament that could not fly it.
            let flag =
                Flag::new(&file[..file.len() - IMAGE.len()], path).map_err(FlagsError::Flag)?;
            if by_name.contains_key(flag.name()) {
                return Err(FlagsError::Flags(ValidationError::of(
                    FlagsCode::SameNameTwice,
                )));
            }
            by_name.insert(flag.name().to_owned(), flag);
        }
        // Names are lower-case letters alone, so comparing them as strings is alphabetical
        // order, with no locale to disagree about it.
        let mut in_order: Vec<String> = by_name.keys().cloned().collect();
        in_order.sort();
        Ok(Self { by_name, in_order })
    }

    /// The flags there are: one for each image under src/assets/images.
    ///
    /// # Panics
    ///
    /// Where the list of images is not one that makes flags, which is a fault in the list.
    #[must_use]
    pub fn there_are() -> &'static Self {
        static THERE_ARE: LazyLock<Flags> =
            LazyLock::new(|| Flags::new(&FLAG_IMAGES).expect("the images there are make flags"));
        &THERE_ARE
    }

    /// The flag named `name`, taken as a flag takes it, or nothing when no flag has that
    /// name.
    ///
    /// Trimmed and lowered as a flag makes a name, so that "AU" finds "au". A name that
    /// could never be a flag needs no refusing here: no flag has it.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Flag> {
        self.by_name.get(&lowercase(trim(name)))
    }

    /// Every flag, in order of its name.
    #[must_use]
    pub fn all(&self) -> Vec<&Flag> {
        self.in_order
            .iter()
            .filter_map(|name| self.by_name.get(name))
            .collect()
    }
}
