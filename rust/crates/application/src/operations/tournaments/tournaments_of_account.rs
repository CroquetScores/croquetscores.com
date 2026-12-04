//! The tournaments each account manages or scores, and the years it has them in, as the admin
//! lists them, and the part each account has in each tournament, as a read model keeps them, so
//! that nothing asked on every request replays a tournament's events to find out (#699). The
//! application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::failure::Failure;

/// The part an account has in one tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartInTournament {
    /// It manages the tournament.
    Manager,
    /// It scores the tournament.
    Scorer,
    /// It has no part in the tournament. An administrator with none is neither: what is asked is
    /// the part the account plays in the tournament, and not what it may do at the site.
    Neither,
}

impl PartInTournament {
    /// The part as the API writes it, and as the TypeScript site names it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Manager => "manager",
            Self::Scorer => "scorer",
            Self::Neither => "neither",
        }
    }
}

/// The part an account has in one tournament, and whether the tournament is archived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartInTournamentOfAccount {
    /// The part it has, which says whether a key of the account may write at all.
    pub part: PartInTournament,
    /// Whether the tournament is archived, found with the part so that asking what a key may do
    /// is one question of the read model and not two.
    pub archived: bool,
}

/// What an account's list holds a tournament as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartInList {
    /// It manages the tournament, or administers the site, which may do to every tournament what
    /// its managers may.
    Manager,
    /// It scores the tournament.
    Scorer,
    /// It has no part in the tournament, and is a world ranking officer of its sport, who looks
    /// after the world ranking names of its players.
    RankingOfficer,
}

impl PartInList {
    /// The part as the TypeScript site names it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Manager => "manager",
            Self::Scorer => "scorer",
            Self::RankingOfficer => "rankingOfficer",
        }
    }
}

/// A tournament an account has a part in, as the admin lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentOfAccount {
    /// The tournament's id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The day it starts, written as the year, the month and the day.
    pub starts: String,
    /// The day it finishes, written the same way.
    pub finishes: String,
    /// Where it is found, as `2026/ac/spring-open`.
    pub address: String,
    /// Whether it is archived.
    pub archived: bool,
    /// The code of the country it is played in.
    pub country: String,
    /// The code of the region of it that it is played in, or nothing where it is in none.
    pub region: Option<String>,
    /// Whether any competition of it that is in use counts towards the world rankings, which a
    /// world ranking officer narrows its list by.
    pub world_rankings: bool,
    /// Whether its organiser ticked national. Never both this and `international`.
    pub national: bool,
    /// Whether its organiser ticked international.
    pub international: bool,
    /// What the list holds it as.
    pub part: PartInList,
}

/// The tournaments each account manages or scores, and the years it has them in.
#[async_trait]
pub trait TournamentsByAccount: Send + Sync + 'static {
    /// The part `account` has in the tournament `tournament`, as its id is written, and whether it
    /// is archived; nothing where there is no such tournament, which is what an id that is no
    /// tournament's is too.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn part_in(
        &self,
        tournament: &str,
        account: &AccountId,
    ) -> Result<Option<PartInTournamentOfAccount>, Failure>;

    /// Those `account` manages or scores on `website` starting in `year`: the newest first, those
    /// starting on the same day by name, and archived ones after all the rest.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn tournaments_of(
        &self,
        account: &AccountId,
        website: Website,
        year: i32,
    ) -> Result<Vec<TournamentOfAccount>, Failure>;

    /// The years `account` has a tournament starting in on `website`, the newest first, each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn years_of(&self, account: &AccountId, website: Website) -> Result<Vec<i32>, Failure>;

    /// Every tournament on `website` starting in `year`, each once and each as one managed, in the
    /// order `tournaments_of` keeps: for an administrator, who may do to every tournament what its
    /// managers may.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn every_tournament(
        &self,
        website: Website,
        year: i32,
    ) -> Result<Vec<TournamentOfAccount>, Failure>;

    /// The years any tournament on `website` starts in, the newest first, each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn every_year(&self, website: Website) -> Result<Vec<i32>, Failure>;

    /// For a world ranking officer: those on `website` starting in `year` that `account` manages
    /// or scores, as `tournaments_of` answers them, and every one of a sport among `sports`
    /// besides, as one whose rankings it looks after, in the order `tournaments_of` keeps.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn tournaments_of_ranking_officer(
        &self,
        account: &AccountId,
        website: Website,
        year: i32,
        sports: &[Sport],
    ) -> Result<Vec<TournamentOfAccount>, Failure>;

    /// The years of the tournaments `tournaments_of_ranking_officer` answers, the newest first,
    /// each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn years_of_ranking_officer(
        &self,
        account: &AccountId,
        website: Website,
        sports: &[Sport],
    ) -> Result<Vec<i32>, Failure>;
}
