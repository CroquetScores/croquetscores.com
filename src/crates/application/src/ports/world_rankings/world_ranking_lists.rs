//! What the application wants of the place the world rankings keep the players they know: the two
//! lists of them, one for each sport that has world rankings. A list is read whole or not at all,
//! since a list read in part would archive or let go of every player it did not reach.

use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// The sports the world rankings keep a list of players for, association croquet's first, which is
/// the order they are imported in. Said once, here, and everything that names one is typed by it.
///
/// Not worked out from the domain's sports that have world rankings: this says which have a list the
/// site can read, which is a file on the rankings' site, a layout to read it by and a table to keep
/// it in. The two are the same today. A sport given world rankings without a list is refused here,
/// rather than asked for a list nobody has written a way to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldRankingSport {
    /// Association croquet, whose code is `ac`.
    AssociationCroquet,
    /// Golf croquet, whose code is `gc`.
    GolfCroquet,
}

impl WorldRankingSport {
    /// Both, in the order they are imported in.
    pub const BOTH: [Self; 2] = [Self::AssociationCroquet, Self::GolfCroquet];

    /// Its code, as the site writes a sport.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::AssociationCroquet => "ac",
            Self::GolfCroquet => "gc",
        }
    }

    /// What whoever runs the site calls it, in what is written for them: what a list that was not
    /// read is refused with, and what the import says as it goes. Not a reader's words, which are
    /// the catalogues'.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::AssociationCroquet => "association croquet",
            Self::GolfCroquet => "golf croquet",
        }
    }
}

/// What a code that is not one of a sport with a list of players is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAWorldRankingSport;

impl fmt::Display for NotAWorldRankingSport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The code is not one of a sport the world rankings keep a list for.")
    }
}

impl std::error::Error for NotAWorldRankingSport {}

impl FromStr for WorldRankingSport {
    type Err = NotAWorldRankingSport;

    /// The sport with the code `code`, where it has a list of players.
    ///
    /// # Errors
    ///
    /// `NotAWorldRankingSport` where no sport with a list has that code.
    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::BOTH
            .into_iter()
            .find(|sport| sport.code() == code)
            .ok_or(NotAWorldRankingSport)
    }
}

/// A full name the list gives to more than one player, and their numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateName {
    /// The full name.
    pub name: String,
    /// The world ranking numbers it is given to, in the order the list gives them.
    pub world_ranking_ids: Vec<i32>,
}

/// What a list was refused for, where the one who is told needs more than the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Nothing more than the code and the message.
    Plainly,
    /// A list that gives one full name to two players, kept apart so that what is told to the
    /// administrator can say which names and which numbers.
    DuplicateNames(Vec<DuplicateName>),
    /// A list that gives a name to a player when the site keeps it for another number, kept apart
    /// for the same reason.
    NamesTaken(Vec<String>),
}

/// A list that was not read, or was not kept. Named by a code, because the code is the contract:
/// the import says it to the administrator who asked, and leaves the sport's players as they were
/// whichever it is.
#[derive(Debug)]
pub struct ListRefused {
    code: &'static str,
    message: String,
    refusal: Refusal,
}

impl ListRefused {
    /// A list refused with `code`, for `message` to say to whoever reads a log.
    #[must_use]
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            refusal: Refusal::Plainly,
        }
    }

    /// A list that gives a full name to more than one player.
    #[must_use]
    pub fn duplicate_names(message: impl Into<String>, duplicates: Vec<DuplicateName>) -> Self {
        Self {
            code: "WorldRankingLists.DuplicateNames",
            message: message.into(),
            refusal: Refusal::DuplicateNames(duplicates),
        }
    }

    /// A list that gives a name to a player when the site keeps it for another.
    #[must_use]
    pub fn name_taken(message: impl Into<String>, names: Vec<String>) -> Self {
        Self {
            code: "WorldRankingLists.NameTaken",
            message: message.into(),
            refusal: Refusal::NamesTaken(names),
        }
    }

    /// The code it was refused with.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Why, for whoever reads a log.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// What more it says.
    #[must_use]
    pub fn refusal(&self) -> &Refusal {
        &self.refusal
    }
}

impl fmt::Display for ListRefused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ListRefused {}

/// A player as the rankings list them, in either sport's list: the number the rankings keep them
/// by, which does not change when their name does, and their full name. A golf croquet player has
/// the country they are from too, since players of one name are told apart by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPlayer {
    /// The number the rankings give them.
    pub world_ranking_id: i32,
    /// Their full name.
    pub name: String,
    /// The site's code for where they are from, where the list says.
    pub country: Option<String>,
}

/// The place the world rankings keep the players they know.
#[async_trait]
pub trait WorldRankingLists: Send + Sync + 'static {
    /// Every player on association croquet's list, each world ranking number once.
    ///
    /// # Errors
    ///
    /// `ListRefused` where the list could not be asked for, or where any of it could not be read.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn association_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure>;

    /// Every player on golf croquet's list, each with their country, each world ranking number once
    /// and each full name and country once.
    ///
    /// # Errors
    ///
    /// `ListRefused` as above, and a list that gives one name and country to two players is refused
    /// as association croquet's is.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn golf_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure>;
}
