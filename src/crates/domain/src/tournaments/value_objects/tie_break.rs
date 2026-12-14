//! How the players of a block who are level on the matches they have won are told apart:
//! one of three, known by its code.
//!
//! It is the block's to say rather than the tournament's, since one tournament can hold
//! blocks run under different regulations. What each way does to the order of the
//! players is the placing of a block's players, and is not said here; this is only which
//! way a block has been told to go by.
//!
//! There is no making a tie break of any other code, so a code that is none of the three
//! is refused rather than taken as the nearest.

use std::str::FromStr;

use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// The one thing a tie break is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieBreakField {
    /// The code.
    Code,
}

impl Field for TieBreakField {
    fn name(self) -> &'static str {
        "code"
    }
}

/// Every rule a tie break can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieBreakCode {
    /// There is no code.
    Missing,
    /// No tie break has the code.
    Unknown,
}

impl Code for TieBreakCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "TieBreak.Missing",
            Self::Unknown => "TieBreak.Unknown",
        }
    }
}

type CodeRule = FieldRule<String, TieBreakField, TieBreakCode>;

static CODES: Validator<String, TieBreakField, TieBreakCode> = Validator::new(
    &[CodeRule {
        field: TieBreakField::Code,
        code: TieBreakCode::Missing,
        is_broken_by: |given| given.is_empty(),
    }],
    &[],
);

/// How the players of a block who are level on the matches they have won are told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TieBreak {
    code: &'static str,
}

impl TieBreak {
    /// Net games, then net hoops, then who beat who among those still level.
    pub const NET_GAMES_NET_HOOPS_WHO_BEAT_WHO: Self = Self {
        code: "net-games-net-hoops-who-beat-who",
    };

    /// Who beat who among those level, and nothing else.
    pub const WHO_BEAT_WHO: Self = Self {
        code: "who-beat-who",
    };

    /// No known way: those level share a placing.
    pub const OTHER: Self = Self { code: "other" };

    /// Every tie break there is.
    pub const ALL: [Self; 3] = [
        Self::NET_GAMES_NET_HOOPS_WHO_BEAT_WHO,
        Self::WHO_BEAT_WHO,
        Self::OTHER,
    ];

    /// What a block goes by until it is told otherwise. It is how blocks were ordered on
    /// the sites the import came from, but those sites did not keep it, so an imported
    /// block is told `other` rather than this.
    pub const UNLESS_TOLD: Self = Self::NET_GAMES_NET_HOOPS_WHO_BEAT_WHO;

    /// What anything that is not a reader goes by.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.code
    }
}

impl FromStr for TieBreak {
    type Err = ValidationError<TieBreakCode>;

    /// The tie break known by `code`, exactly as it is written.
    ///
    /// Not trimmed or lowered: a tie break is picked from a list rather than typed, so a
    /// code written any other way is a mistake in whatever gave it.
    ///
    /// # Errors
    ///
    /// `TieBreak.Missing` where there is no code, and `TieBreak.Unknown` where no tie
    /// break has it.
    fn from_str(code: &str) -> Result<Self, Self::Err> {
        CODES.ensure_valid(&code.to_owned())?;
        Self::ALL
            .into_iter()
            .find(|known| known.code == code)
            .ok_or_else(|| ValidationError::of(TieBreakCode::Unknown))
    }
}
