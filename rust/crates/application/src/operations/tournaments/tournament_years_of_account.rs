//! The years the account the reader is signed in to has tournaments in, for the admin's list of
//! its tournaments a year at a time (`tournament_years_of_account.feature`).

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
use crate::operations::tournaments::tournaments_of_account::TournamentsByAccount;
use crate::query::Query;
use crate::query_handler::QueryHandler;

/// The years the account the reader is signed in to has a tournament starting in on the website
/// being read, the newest first, each once. It names that account and never one the reader chose,
/// so nobody can learn which years another account has tournaments in.
#[derive(Debug)]
pub struct TournamentYearsOfAccount {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The website being read, by its host.
    pub website: String,
}

impl Query for TournamentYearsOfAccount {
    type Answer = Vec<i32>;
}

/// What asking for an account's years is done by.
pub struct TournamentYearsOfAccountHandler<E: EventStore<Event = Event>> {
    by_account: Arc<dyn TournamentsByAccount>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentYearsOfAccountHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentYearsOfAccountHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentYearsOfAccountHandler<E> {
    /// Asking `by_account` for the years, as the account kept in `accounts` asks.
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

/// An administrator is answered every year a tournament on the website starts in, since it may do
/// to every tournament what its managers may, and a world ranking officer the years of its own
/// tournaments and of every one of a sport whose rankings it looks after besides. Anybody else is
/// answered the years of the tournaments it manages or scores.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentYearsOfAccountHandler<E> {
    type Query = TournamentYearsOfAccount;

    async fn handle(&self, query: &TournamentYearsOfAccount) -> Result<Vec<i32>, Failure> {
        // Not `asked_by`, which refuses a forgotten account and one with no events: the TypeScript
        // site asks as the id alone for both, and an account with no tournaments has no years to
        // tell anybody, so there is nothing a refusal would keep from them.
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
            Asker::Administrator(_) => self.by_account.every_year(website).await,
            Asker::WorldRankingOfficer { account, sports } => {
                self.by_account
                    .years_of_ranking_officer(&account, website, &sports)
                    .await
            }
            Asker::Account(account) => self.by_account.years_of(&account, website).await,
        }
    }
}
