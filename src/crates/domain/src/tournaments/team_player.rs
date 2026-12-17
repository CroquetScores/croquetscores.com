//! A player in one team of a tournament played by teams, and in that team alone. They have a
//! name, and may have a name the world rankings know them by, and nothing else of their own: the
//! team they play for is what they represent, and the team flies the flag.
//!
//! A player has an order, which is where they come when the team lists its players, lowest first,
//! and a slug, which finds them within the tournament; both are the tournament's to give, since
//! it is the one that knows every team's players. A player keeps their slug whatever else
//! changes, so that a link to them still finds them. A player is never altered: updating, giving
//! a new order, archiving and restoring each give the player as they are afterwards, and asking
//! for what they already are gives them back as they are.
//!
//! Two players are the same player when their ids are, whatever they are called.

mod id;

pub use id::{TeamPlayerId, TeamPlayerKind};

use std::fmt;
use std::str::FromStr;

use super::anonymised_player::{anonymised_name_of, anonymised_slug_of};
use super::is_named_bye::is_named_bye;
use super::tournament_player::world_ranking_player_id_of;
use super::value_objects::world_ranking_name::{WorldRankingName, WorldRankingNameCode};
use crate::accounts::value_objects::person_name::{PersonName, PersonNameCode};
use crate::text::Slug;
use crate::tournaments::orders::{OrderError, check_order};
use crate::validation::{Code, ValidationError};

/// Every rule a player in a team can break, besides those of a person's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamPlayerCode {
    /// The order is not a whole number the platform holds exactly.
    OrderNotWhole,
    /// The order is less than 1.
    OrderTooSmall,
    /// The player has games, so cannot be archived.
    HasGames,
    /// The player is archived, and can only be restored.
    Archived,
    /// The name is a bye's.
    NamedBye,
    /// The player is anonymised, and their name is not said again.
    Anonymised,
}

impl TeamPlayerCode {
    /// The code of the rule broken.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OrderNotWhole => "TeamPlayer.OrderNotWhole",
            Self::OrderTooSmall => "TeamPlayer.OrderTooSmall",
            Self::HasGames => "TeamPlayer.HasGames",
            Self::Archived => "TeamPlayer.Archived",
            Self::NamedBye => "TeamPlayer.NamedBye",
            Self::Anonymised => "TeamPlayer.Anonymised",
        }
    }
}

/// Why a player could not be made or changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamPlayerError {
    /// The player's own rules.
    Player(TeamPlayerCode),
    /// A person's name is refused.
    Name(ValidationError<PersonNameCode>),
    /// The world ranking name is refused.
    WorldRankingName(ValidationError<WorldRankingNameCode>),
}

impl TeamPlayerError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Player(code) => code.as_str(),
            Self::Name(refusal) => refusal.code().as_str(),
            Self::WorldRankingName(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for TeamPlayerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TeamPlayerError {}

fn order_of(order: f64) -> Result<i64, TeamPlayerError> {
    check_order(order).map_err(|refusal| {
        TeamPlayerError::Player(match refusal {
            OrderError::NotWhole => TeamPlayerCode::OrderNotWhole,
            OrderError::TooSmall => TeamPlayerCode::OrderTooSmall,
        })
    })
}

/// What a player in a team is, as it is given, before anything is asked of it.
#[derive(Debug, Clone, Copy)]
pub struct TeamPlayerDetails<'a> {
    /// What they are called.
    pub name: &'a str,
    /// The name the world rankings know them by, if any: nothing, or blank, for none.
    pub world_ranking_name: Option<&'a str>,
    /// The site's id for the world ranking player they are tied to, if any: nothing, or blank,
    /// for none.
    pub world_ranking_player_id: Option<&'a str>,
}

// What a player is called, in the tournament and in the world rankings.
struct Named {
    name: PersonName,
    world_ranking_name: Option<WorldRankingName>,
}

/// A player in one team of a tournament.
#[derive(Debug, Clone)]
pub struct TeamPlayer {
    id: TeamPlayerId,
    name: PersonName,
    world_ranking_name: Option<WorldRankingName>,
    world_ranking_player_id: Option<String>,
    slug: Slug,
    order: i64,
    archived: bool,
    anonymised: bool,
}

impl TeamPlayer {
    /// The new player known by `id` that `details` describe, found at `slug` and in `order`, not
    /// archived.
    ///
    /// # Errors
    ///
    /// The first rule broken: the name first, then the world ranking name, then the order.
    pub fn new(
        id: TeamPlayerId,
        details: &TeamPlayerDetails<'_>,
        slug: Slug,
        order: f64,
    ) -> Result<Self, TeamPlayerError> {
        let named = Self::named_of(details)?;
        let order = order_of(order)?;
        Ok(Self {
            id,
            name: named.name,
            world_ranking_name: named.world_ranking_name,
            world_ranking_player_id: world_ranking_player_id_of(details.world_ranking_player_id),
            slug,
            order,
            archived: false,
            anonymised: false,
        })
    }

    /// What `details` break, as making a player of them would, for whatever asks before the
    /// tournament has said where the player comes.
    ///
    /// # Errors
    ///
    /// The first rule the details break.
    pub fn ensure_valid(details: &TeamPlayerDetails<'_>) -> Result<(), TeamPlayerError> {
        Self::named_of(details).map(|_| ())
    }

    // A test has no byes, but a score against "Bye" reads as a match nobody played, and a player
    // is never a bye in one kind of tournament and a name in another. What is a bye is what it is
    // for a tournament's player, so "Bye 2" is a bye and "Bye / Bassett" is a name.
    fn named_of(details: &TeamPlayerDetails<'_>) -> Result<Named, TeamPlayerError> {
        let name = PersonName::new(details.name).map_err(TeamPlayerError::Name)?;
        if is_named_bye(details.name) {
            return Err(TeamPlayerError::Player(TeamPlayerCode::NamedBye));
        }
        let world_ranking_name = WorldRankingName::new(details.world_ranking_name.unwrap_or(""))
            .map_err(TeamPlayerError::WorldRankingName)?;
        Ok(Named {
            name,
            world_ranking_name,
        })
    }

    /// What they are known by.
    #[must_use]
    pub fn id(&self) -> &TeamPlayerId {
        &self.id
    }

    /// What they are called.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// The name the world rankings know them by, or nothing where none was given.
    #[must_use]
    pub fn world_ranking_name(&self) -> Option<&WorldRankingName> {
        self.world_ranking_name.as_ref()
    }

    /// The site's id for the world ranking player they are tied to, or nothing where they are
    /// tied to nobody.
    #[must_use]
    pub fn world_ranking_player_id(&self) -> Option<&str> {
        self.world_ranking_player_id.as_deref()
    }

    /// What finds the player within the tournament.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// Where the player comes when the team lists its players, lowest first.
    #[must_use]
    pub fn order(&self) -> i64 {
        self.order
    }

    /// Whether they are archived.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.archived
    }

    /// Whether they are anonymised.
    #[must_use]
    pub fn anonymised(&self) -> bool {
        self.anonymised
    }

    /// The same player, anonymised, as a tournament's player is (`TournamentPlayer::anonymise`):
    /// called, known in the world rankings and found by what an anonymised player is, from their
    /// id, tied to no world ranking player, and nothing else about them changed.
    ///
    /// # Panics
    ///
    /// Never in practice: the name an anonymised player is called is a person's name and a world
    /// ranking name, and what they are found at is a slug.
    #[must_use]
    pub fn anonymise(&self) -> Self {
        let name = anonymised_name_of(self.id.uuid());
        Self {
            name: PersonName::new(&name).expect("an anonymised player's name is a name"),
            world_ranking_name: WorldRankingName::new(&name)
                .expect("an anonymised player's name is a world ranking name"),
            slug: Slug::from_str(&anonymised_slug_of(self.id.uuid()))
                .expect("an anonymised player's slug is a slug"),
            world_ranking_player_id: None,
            anonymised: true,
            ..self.clone()
        }
    }

    /// The same player, as `details` describe them, asked what a new player is asked.
    ///
    /// # Errors
    ///
    /// `TeamPlayer.Anonymised` for an anonymised player, since an update says their name again;
    /// `TeamPlayer.Archived` for an archived player; and otherwise the first rule the details
    /// break.
    pub fn update(&self, details: &TeamPlayerDetails<'_>) -> Result<Self, TeamPlayerError> {
        if self.anonymised {
            return Err(TeamPlayerError::Player(TeamPlayerCode::Anonymised));
        }
        self.ensure_in_use()?;
        self.updated(details)
    }

    /// The same player, as `details` describe them, where the site follows the rankings' rename
    /// rather than a manager changing them: archived or not, and left so, since a player the
    /// rankings knew by name and no tie finds again would otherwise lose them for good
    /// (`follow_team_player_world_ranking_rename.feature`).
    ///
    /// # Errors
    ///
    /// `TeamPlayer.Anonymised` for an anonymised player, since an update says their name again;
    /// and otherwise the first rule the details break.
    pub fn following_the_rankings(
        &self,
        details: &TeamPlayerDetails<'_>,
    ) -> Result<Self, TeamPlayerError> {
        if self.anonymised {
            return Err(TeamPlayerError::Player(TeamPlayerCode::Anonymised));
        }
        self.updated(details)
    }

    fn updated(&self, details: &TeamPlayerDetails<'_>) -> Result<Self, TeamPlayerError> {
        let named = Self::named_of(details)?;
        Ok(Self {
            id: self.id.clone(),
            name: named.name,
            world_ranking_name: named.world_ranking_name,
            world_ranking_player_id: world_ranking_player_id_of(details.world_ranking_player_id),
            slug: self.slug.clone(),
            order: self.order,
            archived: self.archived,
            anonymised: false,
        })
    }

    /// The player, given `order`, which is the tournament's to work out.
    ///
    /// # Errors
    ///
    /// The first rule the order breaks.
    pub fn with_order(&self, order: f64) -> Result<Self, TeamPlayerError> {
        let order = order_of(order)?;
        Ok(Self {
            order,
            ..self.clone()
        })
    }

    /// Where the player is archived, and can only be restored: for whatever would play them or
    /// move them.
    ///
    /// # Errors
    ///
    /// `TeamPlayer.Archived` where the player is archived.
    pub fn ensure_in_use(&self) -> Result<(), TeamPlayerError> {
        if self.archived {
            Err(TeamPlayerError::Player(TeamPlayerCode::Archived))
        } else {
            Ok(())
        }
    }

    /// The player, archived. Whether they have games is not theirs to know, so whatever asks
    /// says.
    ///
    /// # Errors
    ///
    /// `TeamPlayer.HasGames` for one with games, since the games would then be against somebody
    /// who is no longer there.
    pub fn archive(&self, has_games: bool) -> Result<Self, TeamPlayerError> {
        if self.archived {
            return Ok(self.clone());
        }
        if has_games {
            return Err(TeamPlayerError::Player(TeamPlayerCode::HasGames));
        }
        Ok(Self {
            archived: true,
            ..self.clone()
        })
    }

    /// The player, no longer archived.
    #[must_use]
    pub fn restore(&self) -> Self {
        Self {
            archived: false,
            ..self.clone()
        }
    }
}

impl PartialEq for TeamPlayer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TeamPlayer {}

impl fmt::Display for TeamPlayer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}
