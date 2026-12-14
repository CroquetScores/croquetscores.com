//! What a tournament knows of one of its competitions: enough to list them in order and to link
//! to each, without reading any of them.
//!
//! The slug is given rather than made from the name, because it is kept when the name is
//! corrected, and because making it unlike every other competition's slug is the tournament's to
//! do. How orders are spaced, and what may be done to an archived competition, are the
//! tournament's too.
//!
//! Two references are to the same competition when their ids are, whatever else differs, since a
//! competition whose name is corrected is still the one whose games were played.

use std::fmt;
use std::str::FromStr;

use crate::text::{Slug, SlugError};
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::orders::{OrderError, check_order};
use crate::tournaments::value_objects::competition_name::{CompetitionName, CompetitionNameCode};
use crate::validation::{Code, ValidationError};

/// Every rule a reference can break, besides those of its name and slug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionReferenceCode {
    /// The order is not a whole number the platform holds exactly.
    OrderNotWhole,
    /// The order is less than 1.
    OrderTooSmall,
}

impl CompetitionReferenceCode {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OrderNotWhole => "CompetitionReference.OrderNotWhole",
            Self::OrderTooSmall => "CompetitionReference.OrderTooSmall",
        }
    }
}

/// Why a reference could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionReferenceError {
    /// The competition's name is refused.
    Name(ValidationError<CompetitionNameCode>),
    /// The slug is not one.
    Slug(SlugError),
    /// The order is not one.
    Order(CompetitionReferenceCode),
}

impl CompetitionReferenceError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Name(refusal) => refusal.code().as_str(),
            Self::Slug(refusal) => refusal.code(),
            Self::Order(code) => code.as_str(),
        }
    }
}

impl fmt::Display for CompetitionReferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CompetitionReferenceError {}

/// What a reference is, as it is given, before anything is asked of it.
#[derive(Debug, Clone, Copy)]
pub struct CompetitionReferenceDetails<'a> {
    /// The competition's name.
    pub name: &'a str,
    /// The part of the tournament's address that finds the competition.
    pub slug: &'a str,
    /// Where the competition comes when the tournament lists them, lowest first.
    pub order: f64,
    /// Whether the competition is archived. Not saying is saying it is not.
    pub archived: Option<bool>,
}

/// What a tournament knows of one of its competitions.
#[derive(Debug, Clone)]
pub struct CompetitionReference {
    id: CompetitionId,
    name: CompetitionName,
    slug: Slug,
    order: i64,
    archived: bool,
}

impl CompetitionReference {
    /// The reference to the competition known by `id` that `details` describe.
    ///
    /// # Errors
    ///
    /// The first rule the details break: the name first, then the slug, then the order.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    pub fn new(
        id: CompetitionId,
        details: &CompetitionReferenceDetails<'_>,
    ) -> Result<Self, CompetitionReferenceError> {
        let name = CompetitionName::new(details.name).map_err(CompetitionReferenceError::Name)?;
        let slug = Slug::from_str(details.slug).map_err(CompetitionReferenceError::Slug)?;
        let order = check_order(details.order).map_err(|refusal| {
            CompetitionReferenceError::Order(match refusal {
                OrderError::NotWhole => CompetitionReferenceCode::OrderNotWhole,
                OrderError::TooSmall => CompetitionReferenceCode::OrderTooSmall,
            })
        })?;
        Ok(Self {
            id,
            name,
            slug,
            order,
            archived: details.archived.unwrap_or(false),
        })
    }

    /// What it is known by.
    #[must_use]
    pub fn id(&self) -> &CompetitionId {
        &self.id
    }

    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &CompetitionName {
        &self.name
    }

    /// The part of the tournament's address that finds the competition.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// Where the competition comes when the tournament lists them, lowest first.
    #[must_use]
    pub fn order(&self) -> i64 {
        self.order
    }

    /// Whether the competition is archived.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.archived
    }
}

impl PartialEq for CompetitionReference {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for CompetitionReference {}

impl fmt::Display for CompetitionReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}
