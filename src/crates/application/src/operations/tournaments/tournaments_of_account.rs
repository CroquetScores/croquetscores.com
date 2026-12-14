//! The tournaments each account manages or scores, and the years it has them in, as the admin
//! lists them, and the part each account has in each tournament, as a read model keeps them, so
//! that nothing asked on every request replays a tournament's events to find out (#699). The
//! application names what it asks; the infrastructure keeps the answer. Asking for the tournaments
//! of the account the reader is signed in to is here too (`tournaments_of_account.feature`), as
//! `TournamentsOfAccount.ts` holds both for the TypeScript site.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::query::Query;
use crate::query_handler::QueryHandler;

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
#[expect(
    clippy::struct_excessive_bools,
    reason = "a tournament as a list shows it, a field to what it says"
)]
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
    /// or scores, as `tournaments_of` answers them, and every one of a sport whose code is among
    /// `sports`, as a world ranking officer holds them, besides, as one whose rankings it looks
    /// after, in the order `tournaments_of` keeps.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn tournaments_of_ranking_officer(
        &self,
        account: &AccountId,
        website: Website,
        year: i32,
        sports: &[String],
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
        sports: &[String],
    ) -> Result<Vec<i32>, Failure>;
}

/// The tournaments the account the reader is signed in to manages or scores on the website being
/// read, starting in `year`. It names that account and never one the reader chose, so nobody can
/// list another account's tournaments.
#[derive(Debug)]
pub struct TournamentsOfAccount {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The website being read, by its host.
    pub website: String,
    /// The year they start in. The TypeScript site refuses one that is not a whole number as
    /// `TournamentsOfAccount.YearNotWhole`; here it is whole by its type, so there is nothing to
    /// refuse.
    pub year: i32,
}

impl Query for TournamentsOfAccount {
    type Answer = Vec<TournamentOfAccount>;
}

/// What asking for an account's tournaments is done by.
pub struct TournamentsOfAccountHandler<E: EventStore<Event = Event>> {
    by_account: Arc<dyn TournamentsByAccount>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentsOfAccountHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsOfAccountHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentsOfAccountHandler<E> {
    /// Asking `by_account` for the tournaments, as the account kept in `accounts` asks.
    #[must_use]
    pub fn new(
        by_account: Arc<dyn TournamentsByAccount>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            by_account,
            accounts,
        }
    }
}

/// An administrator is answered every tournament on the website, as one it manages, since it may
/// do to every tournament what its managers may, and a world ranking officer its own tournaments
/// and every one of a sport whose rankings it looks after besides. Anybody else is answered the
/// tournaments it manages or scores.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentsOfAccountHandler<E> {
    type Query = TournamentsOfAccount;

    async fn handle(
        &self,
        query: &TournamentsOfAccount,
    ) -> Result<Vec<TournamentOfAccount>, Failure> {
        // Not `asked_by`, which refuses a forgotten account and one with no events, for the reason
        // asking for the account's years gives (tournament_years_of_account.rs).
        let id = AccountId::from_str(&query.account).map_err(|broken| {
            Refused::new(broken.code(), "The account asking is not an account's id.")
        })?;
        let asker = self
            .accounts
            .load(&id)
            .await?
            .map_or(Asker::Account(id), |account| account.asker());
        // After the account, as the TypeScript site does, so that a request wrong in both is
        // refused for the account in both.
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        match asker {
            Asker::Administrator(_) => self.by_account.every_tournament(website, query.year).await,
            Asker::WorldRankingOfficer { account, sports } => {
                self.by_account
                    .tournaments_of_ranking_officer(&account, website, query.year, &sports)
                    .await
            }
            Asker::Account(account) => {
                self.by_account
                    .tournaments_of(&account, website, query.year)
                    .await
            }
        }
    }
}
