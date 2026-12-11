//! The format a tournament is played in: one of five, known by its name, with a code
//! worked out from the name for whatever is not a reader.
//!
//! There is no making a format of any other name, so the five are the only ones there
//! are, and a name that is none of them is refused rather than taken as the nearest.

use std::str::FromStr;

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// The one thing a format is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentFormatField {
    /// The name.
    Name,
}

impl Field for TournamentFormatField {
    fn name(self) -> &'static str {
        "name"
    }
}

/// Every rule a tournament format can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentFormatCode {
    /// There is no name.
    Missing,
    /// No format has the name.
    Unknown,
}

impl Code for TournamentFormatCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TournamentFormat.Missing",
            Self::Unknown => "TournamentFormat.Unknown",
        }
    }
}

type NameRule = FieldRule<String, TournamentFormatField, TournamentFormatCode>;

static NAMES: Validator<String, TournamentFormatField, TournamentFormatCode> = Validator::new(
    &[NameRule {
        field: TournamentFormatField::Name,
        code: TournamentFormatCode::Missing,
        is_broken_by: |given| given.is_empty(),
    }],
    &[],
);

/// The format a tournament is played in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TournamentFormat {
    name: &'static str,
    is_team_format: bool,
    has_groups: bool,
}

impl TournamentFormat {
    /// Standard.
    pub const STANDARD: Self = Self {
        name: "Standard",
        is_team_format: false,
        has_groups: true,
    };

    /// Teams.
    pub const TEAMS: Self = Self {
        name: "Teams",
        is_team_format: true,
        has_groups: true,
    };

    /// The Eire Cup.
    pub const EIRE_CUP: Self = Self {
        name: "Eire Cup",
        is_team_format: true,
        has_groups: false,
    };

    /// The Interstate Shield.
    pub const INTERSTATE_SHIELD: Self = Self {
        name: "Interstate Shield",
        is_team_format: true,
        has_groups: false,
    };

    /// The GC World Team Championship.
    pub const GC_WORLD_TEAM_CHAMPIONSHIP: Self = Self {
        name: "GC World Team Championship",
        is_team_format: true,
        has_groups: true,
    };

    /// Every format there is.
    pub const ALL: [Self; 5] = [
        Self::STANDARD,
        Self::TEAMS,
        Self::EIRE_CUP,
        Self::INTERSTATE_SHIELD,
        Self::GC_WORLD_TEAM_CHAMPIONSHIP,
    ];

    /// What a reader calls it.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.name
    }

    /// Its name in lower case, a hyphen between the words: what an address or a record of
    /// a tournament goes by.
    #[must_use]
    pub fn code(self) -> String {
        self.name.to_lowercase().replace(' ', "-")
    }

    /// Whether it is played by teams, which every format but Standard is.
    #[must_use]
    pub fn is_team_format(self) -> bool {
        self.is_team_format
    }

    /// Whether its tests may be put in groups. The regulations of the Eire Cup and the
    /// Interstate Shield have none, so a group named there is a mistake rather than a
    /// choice; the other formats are played in groups as often as not.
    #[must_use]
    pub fn has_groups(self) -> bool {
        self.has_groups
    }

    /// Whether a tournament in it draws a test level on matches unless it is said not
    /// to, rather than deciding one on net games and hoops. Only the GC World Team
    /// Championship does, as it always has.
    #[must_use]
    pub fn draws_level_tests(self) -> bool {
        self == Self::GC_WORLD_TEAM_CHAMPIONSHIP
    }

    /// Whether its teams are ranked by net matches, which are then shown, in place of the
    /// matches won. Only the Interstate Shield does: its rules rank by them, and a lost
    /// match is then worse than a drawn one.
    #[must_use]
    pub fn ranks_by_net_matches(self) -> bool {
        self == Self::INTERSTATE_SHIELD
    }
}

impl FromStr for TournamentFormat {
    type Err = ValidationError<TournamentFormatCode>;

    /// The format named `name`, exactly as it is written.
    ///
    /// Not trimmed or lowered: a format is picked from a list rather than typed, so a
    /// name written any other way is a mistake in whatever gave it.
    ///
    /// # Errors
    ///
    /// `TournamentFormat.Missing` where there is no name, and `TournamentFormat.Unknown`
    /// where no format has it.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        NAMES.ensure_valid(&name.to_owned())?;
        Self::ALL
            .into_iter()
            .find(|known| known.name == name)
            .ok_or_else(|| ValidationError::of(TournamentFormatCode::Unknown))
    }
}
