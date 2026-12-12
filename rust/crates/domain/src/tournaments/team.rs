//! A team in a tournament played by teams, and in that tournament alone. It has a name, a short
//! name that its tests are called by, and may fly a flag, and it keeps its own players.
//!
//! A team has an order, which is where it comes when the tournament lists its teams, and a slug,
//! which finds it within the tournament; both are the tournament's to give, since it is the one
//! that knows every team's.
//!
//! An archived team keeps everything it is, its players among them, and can only be restored: it
//! is not changed, nothing is done to its players, and it is not moved. A team is never altered:
//! each change gives the team as it is afterwards, and asking for what it already is gives it
//! back as it is. Two teams are the same team when their ids are.

mod id;

pub use id::{TeamId, TeamKind};

use std::fmt;

use super::team_player::TeamPlayer;
use super::value_objects::flag::Flag;
use super::value_objects::flags::Flags;
use super::value_objects::team_name::{TeamName, TeamNameCode};
use super::value_objects::team_short_name::{TeamShortName, TeamShortNameCode};
use crate::text::Slug;
use crate::tournaments::orders::{OrderError, check_order};
use crate::validation::{Code, ValidationError};

/// Every rule a team can break, besides those of its name and short name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamCode {
    /// The flag is none of the flags there are.
    NoSuchFlag,
    /// The short name is longer than the name it shortens.
    ShortNameLongerThanName,
    /// The order is not a whole number the platform holds exactly.
    OrderNotWhole,
    /// The order is less than 1.
    OrderTooSmall,
    /// The team is archived, and can only be restored.
    Archived,
    /// The team plays in a test, so cannot be archived.
    InATest,
}

impl TeamCode {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoSuchFlag => "Team.NoSuchFlag",
            Self::ShortNameLongerThanName => "Team.ShortNameLongerThanName",
            Self::OrderNotWhole => "Team.OrderNotWhole",
            Self::OrderTooSmall => "Team.OrderTooSmall",
            Self::Archived => "Team.Archived",
            Self::InATest => "Team.InATest",
        }
    }
}

/// Why a team could not be made or changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamError {
    /// The team's own rules.
    Team(TeamCode),
    /// The name is refused.
    Name(ValidationError<TeamNameCode>),
    /// The short name is refused.
    ShortName(ValidationError<TeamShortNameCode>),
}

impl TeamError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Team(code) => code.as_str(),
            Self::Name(refusal) => refusal.code().as_str(),
            Self::ShortName(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for TeamError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TeamError {}

fn order_of(order: f64) -> Result<i64, TeamError> {
    check_order(order).map_err(|refusal| {
        TeamError::Team(match refusal {
            OrderError::NotWhole => TeamCode::OrderNotWhole,
            OrderError::TooSmall => TeamCode::OrderTooSmall,
        })
    })
}

/// What a team is, as it is given, before anything is asked of it.
#[derive(Debug, Clone, Copy)]
pub struct TeamDetails<'a> {
    /// What it is called.
    pub name: &'a str,
    /// What its tests are called by.
    pub short_name: &'a str,
    /// The name of the flag it flies, if any.
    pub flag: Option<&'a str>,
}

struct Named {
    name: TeamName,
    short_name: TeamShortName,
    flag: Option<Flag>,
}

/// A team in a tournament played by teams.
#[derive(Debug, Clone)]
pub struct Team {
    id: TeamId,
    name: TeamName,
    short_name: TeamShortName,
    flag: Option<Flag>,
    slug: Slug,
    order: i64,
    archived: bool,
    // By the written id, in the order they were first given. How they are listed is `players`.
    players: Vec<TeamPlayer>,
}

impl Team {
    /// The new team known by `id` that `details` describe, found at `slug` and in `order`, not
    /// archived and with no players.
    ///
    /// # Errors
    ///
    /// The first rule broken: the name, the short name, the two together, the flag, then the
    /// order.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn new(
        id: TeamId,
        details: &TeamDetails<'_>,
        slug: Slug,
        order: f64,
    ) -> Result<Self, TeamError> {
        let named = Self::named_from(details)?;
        let order = order_of(order)?;
        Ok(Self {
            id,
            name: named.name,
            short_name: named.short_name,
            flag: named.flag,
            slug,
            order,
            archived: false,
            players: Vec::new(),
        })
    }

    /// What `details` break, as making a team of them would, for whatever asks before the
    /// tournament has said where the team comes.
    ///
    /// # Errors
    ///
    /// The first rule the details break.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn ensure_valid(details: &TeamDetails<'_>) -> Result<(), TeamError> {
        Self::named_from(details).map(|_| ())
    }

    fn named_from(details: &TeamDetails<'_>) -> Result<Named, TeamError> {
        let name = TeamName::new(details.name).map_err(TeamError::Name)?;
        let short_name = TeamShortName::new(details.short_name).map_err(TeamError::ShortName)?;
        // A short name longer than the name it shortens is the two typed the wrong way round. One
        // as long is a name that is short already.
        if short_name.length() > name.length() {
            return Err(TeamError::Team(TeamCode::ShortNameLongerThanName));
        }
        let flag = Self::flag_named(details.flag)?;
        Ok(Named {
            name,
            short_name,
            flag,
        })
    }

    // Refused rather than kept as a name, as a player's is: a flag that is none of the flags there
    // are would be a flag nobody could see.
    fn flag_named(name: Option<&str>) -> Result<Option<Flag>, TeamError> {
        name.map_or(Ok(None), |name| {
            Flags::there_are()
                .find(name)
                .cloned()
                .map(Some)
                .ok_or(TeamError::Team(TeamCode::NoSuchFlag))
        })
    }

    /// What it is known by.
    #[must_use]
    pub fn id(&self) -> &TeamId {
        &self.id
    }

    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &TeamName {
        &self.name
    }

    /// What its tests are called by.
    #[must_use]
    pub fn short_name(&self) -> &TeamShortName {
        &self.short_name
    }

    /// The flag shown beside its name, or nothing.
    #[must_use]
    pub fn flag(&self) -> Option<&Flag> {
        self.flag.as_ref()
    }

    /// The part of the tournament's address that finds the team.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// Where the team comes when the tournament lists its teams, lowest first.
    #[must_use]
    pub fn order(&self) -> i64 {
        self.order
    }

    /// Whether it is archived.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.archived
    }

    /// Its players, lowest order first, the archived after all the others whatever their order,
    /// as a tournament lists its own.
    #[must_use]
    pub fn players(&self) -> Vec<&TeamPlayer> {
        let by_order = self.players_by_order();
        by_order
            .iter()
            .filter(|player| !player.archived())
            .chain(by_order.iter().filter(|player| player.archived()))
            .copied()
            .collect()
    }

    /// Every player lowest order first, archived or not: the order that room to move into and
    /// spacing out are reckoned in, since an archived player's order still counts. Players of the
    /// same order stay in the order they were given.
    #[must_use]
    pub fn players_by_order(&self) -> Vec<&TeamPlayer> {
        let mut players: Vec<&TeamPlayer> = self.players.iter().collect();
        players.sort_by_key(|player| player.order());
        players
    }

    /// The player `written`, or nothing where the team has no such player.
    #[must_use]
    pub fn player_written(&self, written: &str) -> Option<&TeamPlayer> {
        self.players
            .iter()
            .find(|player| player.id().value() == written)
    }

    /// The same team, as `details` describe it, keeping its id, its slug, its order and its
    /// players.
    ///
    /// # Errors
    ///
    /// `Team.Archived` for an archived team, and otherwise the first rule the details break.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn update(&self, details: &TeamDetails<'_>) -> Result<Self, TeamError> {
        self.ensure_in_use()?;
        let named = Self::named_from(details)?;
        Ok(Self {
            name: named.name,
            short_name: named.short_name,
            flag: named.flag,
            archived: false,
            ..self.clone()
        })
    }

    /// The team, given `order`, which is the tournament's to work out.
    ///
    /// # Errors
    ///
    /// The first rule the order breaks.
    pub fn with_order(&self, order: f64) -> Result<Self, TeamError> {
        let order = order_of(order)?;
        Ok(Self {
            order,
            ..self.clone()
        })
    }

    /// The team with `player` among its players, in the place of the one they were.
    #[must_use]
    pub fn with_player(&self, player: TeamPlayer) -> Self {
        let mut players = self.players.clone();
        match players.iter_mut().find(|known| known.id() == player.id()) {
            Some(place) => *place = player,
            None => players.push(player),
        }
        Self {
            players,
            ..self.clone()
        }
    }

    /// Where the team cannot be moved: an archived team can only be restored.
    ///
    /// # Errors
    ///
    /// `Team.Archived`.
    pub fn ensure_movable(&self) -> Result<(), TeamError> {
        self.ensure_in_use()
    }

    /// Where the team is archived and so can only be restored: its players are not added,
    /// changed, put in order, archived or restored, and no test is played with it.
    ///
    /// # Errors
    ///
    /// `Team.Archived`.
    pub fn ensure_in_use(&self) -> Result<(), TeamError> {
        if self.archived {
            Err(TeamError::Team(TeamCode::Archived))
        } else {
            Ok(())
        }
    }

    /// The team, archived. Whether it plays in a test is the tournament's to know, so it says.
    ///
    /// # Errors
    ///
    /// `Team.InATest` for one that does, since the test would then be against a team no longer
    /// there.
    pub fn archive(&self, in_a_test: bool) -> Result<Self, TeamError> {
        if self.archived {
            return Ok(self.clone());
        }
        if in_a_test {
            return Err(TeamError::Team(TeamCode::InATest));
        }
        Ok(Self {
            archived: true,
            ..self.clone()
        })
    }

    /// The team, no longer archived.
    #[must_use]
    pub fn restore(&self) -> Self {
        Self {
            archived: false,
            ..self.clone()
        }
    }
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Team {}

impl fmt::Display for Team {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}
