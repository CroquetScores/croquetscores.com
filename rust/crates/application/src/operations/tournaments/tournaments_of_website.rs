//! The tournaments of each website as a read model keeps them, for the questions that ask them
//! across the sites. The application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::failure::Failure;

/// A tournament as a row of a list shows it and leads to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentOfWebsite {
    /// The tournament's id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The day it starts, written as the year, the month and the day.
    pub starts: String,
    /// The day it finishes, written the same way.
    pub finishes: String,
    /// The code of the country it is played in.
    pub country: String,
    /// The code of the region of it that it is played in, or nothing where it is in none.
    pub region: Option<String>,
    /// The code of its sport.
    pub sport: String,
    /// Where it is found, as `2026/ac/spring-open`.
    pub address: String,
    /// Whether its organiser ticked national. Never both this and `international`.
    pub national: bool,
    /// Whether its organiser ticked international.
    pub international: bool,
}

/// The tournaments of each website, none of them archived: an archived tournament is not one a
/// reader is sent to.
#[async_trait]
pub trait TournamentsByWebsite: Send + Sync + 'static {
    /// Every tournament of every website, each with its sport, the soonest first and those
    /// starting on the same day by name.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn with_sports(&self) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// The years `website` has a tournament starting in, of `sport` where one is given, the newest
    /// first, each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn years_of(&self, website: Website, sport: Option<Sport>) -> Result<Vec<i32>, Failure>;
}
