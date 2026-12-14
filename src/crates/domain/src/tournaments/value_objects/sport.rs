//! The sport a tournament is played in: one of five, known by its code and shown by its
//! name.
//!
//! The codes are given rather than worked out from the names, because they are the short
//! forms players already use, and those follow no rule: American 6 Wicket is "a6w", and
//! Ricochet is "rc".

use std::str::FromStr;

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// The one thing a sport is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SportField {
    /// The code.
    Code,
}

impl Field for SportField {
    fn name(self) -> &'static str {
        "code"
    }
}

/// Every rule a sport can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SportCode {
    /// There is no code.
    Missing,
    /// No sport has the code.
    Unknown,
}

impl Code for SportCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "Sport.Missing",
            Self::Unknown => "Sport.Unknown",
        }
    }
}

type CodeRule = FieldRule<String, SportField, SportCode>;

static CODES: Validator<String, SportField, SportCode> = Validator::new(
    &[CodeRule {
        field: SportField::Code,
        code: SportCode::Missing,
        is_broken_by: |given| given.is_empty(),
    }],
    &[],
);

/// The sport a tournament is played in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sport {
    code: &'static str,
    name: &'static str,
    has_world_rankings: bool,
    counts_towards_world_rankings: bool,
}

impl Sport {
    /// Association Croquet.
    pub const ASSOCIATION_CROQUET: Self = Self {
        code: "ac",
        name: "Association Croquet",
        has_world_rankings: true,
        counts_towards_world_rankings: true,
    };

    /// Golf Croquet.
    pub const GOLF_CROQUET: Self = Self {
        code: "gc",
        name: "Golf Croquet",
        has_world_rankings: true,
        counts_towards_world_rankings: true,
    };

    /// American 6 Wicket. Ranked as golf croquet is, but its players are known to the
    /// rankings by their own names, so it has no list of players and its players are
    /// never asked for a world ranking name.
    pub const AMERICAN_6_WICKET: Self = Self {
        code: "a6w",
        name: "American 6 Wicket",
        has_world_rankings: false,
        counts_towards_world_rankings: true,
    };

    /// Ricochet.
    pub const RICOCHET: Self = Self {
        code: "rc",
        name: "Ricochet",
        has_world_rankings: false,
        counts_towards_world_rankings: false,
    };

    /// Gateball.
    pub const GATEBALL: Self = Self {
        code: "gb",
        name: "Gateball",
        has_world_rankings: false,
        counts_towards_world_rankings: false,
    };

    /// Every sport there is.
    pub const ALL: [Self; 5] = [
        Self::ASSOCIATION_CROQUET,
        Self::GOLF_CROQUET,
        Self::AMERICAN_6_WICKET,
        Self::RICOCHET,
        Self::GATEBALL,
    ];

    /// Whether it is ranked across the world, so that its players have a name the world
    /// rankings know them by to ask for.
    #[must_use]
    pub fn has_world_rankings(self) -> bool {
        self.has_world_rankings
    }

    /// Whether a tournament of it may count towards the world rankings, and is sent to
    /// them. A sport can be ranked without its players having a name of their own there,
    /// as American 6 Wicket is.
    #[must_use]
    pub fn counts_towards_world_rankings(self) -> bool {
        self.counts_towards_world_rankings
    }

    /// The most hoops a game of it is played to unless a competition says otherwise: 13 in
    /// golf croquet, where a game is the first to win 7 of 13, and 26 in the rest, which
    /// are not played to a shorter number as a rule.
    #[must_use]
    pub fn usual_maximum_hoops(self) -> u32 {
        if self.code == "gc" { 13 } else { 26 }
    }

    /// How it is known: the short form players use.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.code
    }

    /// What a reader calls it.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.name
    }
}

impl FromStr for Sport {
    type Err = ValidationError<SportCode>;

    /// The sport whose code is `code`, exactly as it is written.
    ///
    /// Not trimmed or lowered: a code is read from an address or a record rather than
    /// typed, so one written any other way is a mistake in whatever gave it.
    ///
    /// # Errors
    ///
    /// `Sport.Missing` where there is no code, and `Sport.Unknown` where no sport has it.
    fn from_str(code: &str) -> Result<Self, Self::Err> {
        CODES.ensure_valid(&code.to_owned())?;
        Self::ALL
            .into_iter()
            .find(|known| known.code == code)
            .ok_or_else(|| ValidationError::of(SportCode::Unknown))
    }
}
