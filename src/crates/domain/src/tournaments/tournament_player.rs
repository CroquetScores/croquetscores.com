//! A player in a tournament, and in that tournament alone: the same person in another tournament
//! is another player, since what they are called, what they play for and which flag they fly can
//! differ between the two.
//!
//! A player has an order, which is where they come when the tournament lists its players, lowest
//! first, and a slug, which finds them within the tournament. How each is given is the
//! tournament's to say, since it is the one that knows every player's. A player keeps their slug
//! whatever else changes, so that a link to them still finds them.
//!
//! A player is never altered: updating, giving a new order, archiving and restoring each give the
//! player as they are afterwards, and leave the one asked unchanged. Asking for what a player
//! already is gives them back as they are, since a form sent twice is not a mistake worth
//! refusing.
//!
//! Two players are the same player when their ids are, whatever else differs, since a player
//! whose name is corrected is still the player who played.

mod id;

pub use id::{TournamentPlayerId, TournamentPlayerKind};

use std::fmt;
use std::str::FromStr;

use super::anonymised_player::{anonymised_name_of, anonymised_slug_of};
use super::is_named_bye::is_named_bye;
use super::value_objects::flag::Flag;
use super::value_objects::flags::Flags;
use super::value_objects::world_ranking_name::{WorldRankingName, WorldRankingNameCode};
use crate::accounts::value_objects::person_name::{PersonName, PersonNameCode};
use crate::text::unicode::letter_or_number::is_letter_or_number;
use crate::text::{Slug, trim};
use crate::tournaments::orders::{OrderError, check_order};
use crate::validation::{Code, ValidationError};

/// Every rule a player can break, besides those of a person's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentPlayerCode {
    /// The flag is none of the flags there are.
    NoSuchFlag,
    /// The handicap is not written as a handicap is.
    HandicapMalformed,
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
    /// The name has neither a letter nor a digit.
    NoLetterOrDigit,
    /// The player is anonymised, and their name is not said again.
    Anonymised,
}

impl TournamentPlayerCode {
    /// The code of the rule broken.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoSuchFlag => "TournamentPlayer.NoSuchFlag",
            Self::HandicapMalformed => "TournamentPlayer.HandicapMalformed",
            Self::OrderNotWhole => "TournamentPlayer.OrderNotWhole",
            Self::OrderTooSmall => "TournamentPlayer.OrderTooSmall",
            Self::HasGames => "TournamentPlayer.HasGames",
            Self::Archived => "TournamentPlayer.Archived",
            Self::NamedBye => "TournamentPlayer.NamedBye",
            Self::NoLetterOrDigit => "TournamentPlayer.NoLetterOrDigit",
            Self::Anonymised => "TournamentPlayer.Anonymised",
        }
    }
}

/// Why a player could not be made or changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TournamentPlayerError {
    /// The player's own rules.
    Player(TournamentPlayerCode),
    /// A person's name is refused.
    Name(ValidationError<PersonNameCode>),
    /// The world ranking name is refused.
    WorldRankingName(ValidationError<WorldRankingNameCode>),
}

impl TournamentPlayerError {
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

impl fmt::Display for TournamentPlayerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TournamentPlayerError {}

/// The world ranking player a player is tied to, as it is given: what is blank was left so, and is
/// nobody. Kept trimmed and not asked any rule, since which world ranking players there
/// are is not the tournament's to know (`add_player.feature`).
#[must_use]
pub fn world_ranking_player_id_of(given: Option<&str>) -> Option<String> {
    given
        .map(trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

fn order_of(order: f64) -> Result<i64, TournamentPlayerError> {
    check_order(order).map_err(|refusal| {
        TournamentPlayerError::Player(match refusal {
            OrderError::NotWhole => TournamentPlayerCode::OrderNotWhole,
            OrderError::TooSmall => TournamentPlayerCode::OrderTooSmall,
        })
    })
}

/// What a player is, as it is given, before anything is asked of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct TournamentPlayerDetails<'a> {
    /// What they are called.
    pub name: &'a str,
    /// The club, region or country they play for, if any.
    pub representing: Option<&'a str>,
    /// Their handicap as a reader would write it, if any.
    pub handicap: Option<&'a str>,
    /// The name of the flag they fly, if any.
    pub flag: Option<&'a str>,
    /// The name the world rankings know them by, if any: nothing, or blank, for none.
    pub world_ranking_name: Option<&'a str>,
    /// The site's id for the world ranking player they are tied to, if any: nothing, or blank,
    /// for none.
    pub world_ranking_player_id: Option<&'a str>,
}

struct Given {
    name: PersonName,
    representing: Option<String>,
    handicap: Option<String>,
    flag: Option<Flag>,
    world_ranking_name: Option<WorldRankingName>,
    world_ranking_player_id: Option<String>,
}

/// A player in a tournament.
#[derive(Debug, Clone)]
pub struct TournamentPlayer {
    id: TournamentPlayerId,
    name: PersonName,
    representing: Option<String>,
    handicap: Option<String>,
    flag: Option<Flag>,
    world_ranking_name: Option<WorldRankingName>,
    world_ranking_player_id: Option<String>,
    slug: Slug,
    order: i64,
    archived: bool,
    anonymised: bool,
}

impl TournamentPlayer {
    /// The new player known by `id` that `details` describe, found at `slug` and in `order`, not
    /// archived.
    ///
    /// # Errors
    ///
    /// The first rule broken: the name first, then the handicap, then the flag, then the world
    /// ranking name, then the order.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn new(
        id: TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        slug: Slug,
        order: f64,
    ) -> Result<Self, TournamentPlayerError> {
        Self::made(id, details, slug, order, false)
    }

    /// What `details` break, as making a player of them would, for whatever asks before the
    /// tournament has said where the player comes.
    ///
    /// # Errors
    ///
    /// The first rule the details break.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn ensure_valid(
        details: &TournamentPlayerDetails<'_>,
    ) -> Result<(), TournamentPlayerError> {
        Self::given_of(details).map(|_| ())
    }

    fn made(
        id: TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        slug: Slug,
        order: f64,
        archived: bool,
    ) -> Result<Self, TournamentPlayerError> {
        let given = Self::given_of(details)?;
        let order = order_of(order)?;
        Ok(Self {
            id,
            name: given.name,
            representing: given.representing,
            handicap: given.handicap,
            flag: given.flag,
            world_ranking_name: given.world_ranking_name,
            world_ranking_player_id: given.world_ranking_player_id,
            slug,
            order,
            archived,
            anonymised: false,
        })
    }

    fn given_of(details: &TournamentPlayerDetails<'_>) -> Result<Given, TournamentPlayerError> {
        let refuse = |code| TournamentPlayerError::Player(code);
        let name = PersonName::new(details.name).map_err(TournamentPlayerError::Name)?;
        // A knockout's byes are entered as byes, so a player standing in for one would be drawn,
        // and played, as a person.
        if is_named_bye(details.name) {
            return Err(refuse(TournamentPlayerCode::NamedBye));
        }
        // The player is found at an address made from their name, and an address is made of
        // letters and digits: a name with neither would leave the player nowhere to be found.
        // Asked here rather than of a person's name, since an account is found at no address
        // made from its name.
        if !details.name.chars().any(is_letter_or_number) {
            return Err(refuse(TournamentPlayerCode::NoLetterOrDigit));
        }
        // What is nothing but whitespace was left blank by whoever typed it, so it is nothing
        // represented rather than something called nothing.
        let representing = details
            .representing
            .map(trim)
            .filter(|represented| !represented.is_empty())
            .map(str::to_owned);
        let handicap = Self::handicap_written(details.handicap)?;
        let flag = Self::flag_named(details.flag)?;
        let world_ranking_name = WorldRankingName::new(details.world_ranking_name.unwrap_or(""))
            .map_err(TournamentPlayerError::WorldRankingName)?;
        Ok(Given {
            name,
            representing,
            handicap,
            flag,
            world_ranking_name,
            world_ranking_player_id: world_ranking_player_id_of(details.world_ranking_player_id),
        })
    }

    // A sign that may be left off, one or two digits, and a fraction of one digit that may be left
    // off. Blank is none, as it is for what they represent. Kept as written, so that "+4" is not
    // shown as "4"; the tournament only shows it, which is why it is not turned into a number.
    fn handicap_written(handicap: Option<&str>) -> Result<Option<String>, TournamentPlayerError> {
        let Some(written) = handicap.map(trim).filter(|written| !written.is_empty()) else {
            return Ok(None);
        };
        let unsigned = written.strip_prefix(['+', '-']).unwrap_or(written);
        let (whole, fraction) = match unsigned.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (unsigned, None),
        };
        let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
        let well_made = (1..=2).contains(&whole.len())
            && digits(whole)
            && fraction.is_none_or(|fraction| fraction.len() == 1 && digits(fraction));
        if well_made {
            Ok(Some(written.to_owned()))
        } else {
            Err(TournamentPlayerError::Player(
                TournamentPlayerCode::HandicapMalformed,
            ))
        }
    }

    // Refused rather than kept as a name: a flag that is none of the flags there are has no image,
    // and would be a flag nobody could see.
    fn flag_named(name: Option<&str>) -> Result<Option<Flag>, TournamentPlayerError> {
        name.map_or(Ok(None), |name| {
            Flags::there_are()
                .find(name)
                .cloned()
                .map(Some)
                .ok_or(TournamentPlayerError::Player(
                    TournamentPlayerCode::NoSuchFlag,
                ))
        })
    }

    /// What they are known by.
    #[must_use]
    pub fn id(&self) -> &TournamentPlayerId {
        &self.id
    }

    /// What they are called.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// The club, region or country they play for, or nothing.
    #[must_use]
    pub fn representing(&self) -> Option<&str> {
        self.representing.as_deref()
    }

    /// Their handicap as it was written, or nothing.
    #[must_use]
    pub fn handicap(&self) -> Option<&str> {
        self.handicap.as_deref()
    }

    /// The flag shown beside their name, or nothing.
    #[must_use]
    pub fn flag(&self) -> Option<&Flag> {
        self.flag.as_ref()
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

    /// What finds them within the tournament, made from their name when added.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// Where the player comes when the tournament lists them, lowest first.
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

    /// The same player, anonymised: called, known in the world rankings and found by what an
    /// anonymised player is, from their id (`anonymised_player.rs`), tied to no world ranking
    /// player, since the tie says who in the rankings they are, and nothing else about them
    /// changed. Archived or not, since archiving keeps a name and this takes it away.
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

    /// Whether they are called by their id alone, as a player anonymised whole is, and not a pair
    /// with one side anonymised, which still says the partner's name.
    #[must_use]
    pub fn anonymised_whole(&self) -> bool {
        self.anonymised && self.name.as_str() == anonymised_name_of(self.id.uuid())
    }

    /// The same player, anonymised as `anonymise` does it, but called, and known in the world
    /// rankings, by `name`: what a pair with one side anonymised is called, which says its
    /// partner's name and so cannot be said from the id alone.
    ///
    /// # Errors
    ///
    /// The rule `name` breaks, where it is no name a player can have.
    ///
    /// # Panics
    ///
    /// Never in practice: what an anonymised player is found at is a slug.
    pub fn anonymise_as(&self, name: &str) -> Result<Self, String> {
        let called = PersonName::new(name).map_err(|why| why.to_string())?;
        let known = WorldRankingName::new(name).map_err(|why| why.to_string())?;
        Ok(Self {
            name: called,
            world_ranking_name: known,
            ..self.anonymise()
        })
    }

    /// The same player, as `details` describe them: everything said again, and each asked what it
    /// is asked of a new player.
    ///
    /// # Errors
    ///
    /// `TournamentPlayer.Anonymised` for an anonymised player, since an update says their name
    /// again; `TournamentPlayer.Archived` for an archived player; and otherwise the first rule the
    /// details break.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn update(
        &self,
        details: &TournamentPlayerDetails<'_>,
    ) -> Result<Self, TournamentPlayerError> {
        if self.anonymised {
            return Err(TournamentPlayerError::Player(
                TournamentPlayerCode::Anonymised,
            ));
        }
        self.ensure_movable()?;
        self.updated(details)
    }

    /// The same player, as `details` describe them, where the site follows the rankings' rename
    /// rather than a manager changing them: archived or not, and left so, since a player the
    /// rankings knew by name and no tie finds again would otherwise lose them for good
    /// (`follow_world_ranking_rename.feature`).
    ///
    /// # Errors
    ///
    /// `TournamentPlayer.Anonymised` for an anonymised player, since an update says their name
    /// again; and otherwise the first rule the details break.
    ///
    /// # Panics
    ///
    /// Never in practice: the images there are make flags.
    pub fn following_the_rankings(
        &self,
        details: &TournamentPlayerDetails<'_>,
    ) -> Result<Self, TournamentPlayerError> {
        if self.anonymised {
            return Err(TournamentPlayerError::Player(
                TournamentPlayerCode::Anonymised,
            ));
        }
        self.updated(details)
    }

    fn updated(
        &self,
        details: &TournamentPlayerDetails<'_>,
    ) -> Result<Self, TournamentPlayerError> {
        let given = Self::given_of(details)?;
        Ok(Self {
            name: given.name,
            representing: given.representing,
            handicap: given.handicap,
            flag: given.flag,
            world_ranking_name: given.world_ranking_name,
            world_ranking_player_id: given.world_ranking_player_id,
            ..self.clone()
        })
    }

    /// The player, given `order`, which is the tournament's to work out: where a player moved or
    /// archived now comes.
    ///
    /// # Errors
    ///
    /// The first rule the order breaks.
    pub fn with_order(&self, order: f64) -> Result<Self, TournamentPlayerError> {
        let order = order_of(order)?;
        Ok(Self {
            order,
            ..self.clone()
        })
    }

    /// Where the player cannot be moved: an archived player can only be restored.
    ///
    /// # Errors
    ///
    /// `TournamentPlayer.Archived`.
    pub fn ensure_movable(&self) -> Result<(), TournamentPlayerError> {
        if self.archived {
            Err(TournamentPlayerError::Player(
                TournamentPlayerCode::Archived,
            ))
        } else {
            Ok(())
        }
    }

    /// The player, archived. Whether they have games is the tournament's to know, so it says.
    ///
    /// # Errors
    ///
    /// `TournamentPlayer.HasGames` for one with games, since the games would then be against
    /// somebody who is no longer there.
    pub fn archive(&self, has_games: bool) -> Result<Self, TournamentPlayerError> {
        if self.archived {
            return Ok(self.clone());
        }
        if has_games {
            return Err(TournamentPlayerError::Player(
                TournamentPlayerCode::HasGames,
            ));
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

impl PartialEq for TournamentPlayer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TournamentPlayer {}

impl fmt::Display for TournamentPlayer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}
