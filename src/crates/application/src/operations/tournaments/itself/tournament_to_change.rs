//! A tournament as a form to change it begins (`tournament_to_change.feature`): everything it is,
//! written as the form writes it, and where it is found now. The website's Edit page names it by an
//! address; an app names it by its id, and fills in what it leaves out of a change from the answer.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::itself::tournament_operations::{
    TournamentAddresses, refuse_unless_it_may_be_changed, tournament_for, tournament_of_website_at,
};
use crate::ports::events::event_store::EventStore;

/// The tournament found at `address`, now or before, as the account the reader is signed in to
/// would change it. It names that account and never one the reader chose.
#[derive(Debug)]
pub struct TournamentToChange {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// Where the tournament is found, now or before: `2026/ac/spring-open`.
    pub address: String,
    /// The website the request came to, as its host is written: a tournament is found on the
    /// website it was made on alone.
    pub website: String,
}

/// A tournament as a form to change it begins: everything it is, written as a form writes it, and
/// where it is found now.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a field to each box of the form"
)]
pub struct ChangingTournament {
    /// Its id, as it is written.
    pub id: String,
    /// Where it is found now: `2026/ac/spring-open`.
    pub address: String,
    /// What it is called.
    pub name: String,
    /// The day it starts, written as the year, the month and the day: `2026-10-03`.
    pub starts: String,
    /// The day it finishes, written as `starts` is.
    pub finishes: String,
    /// The moment it starts, as it is kept: `2026-10-02T23:00:00.000Z`. The form shows only the
    /// day, and sends back midnight of it; a change that does not say when the tournament starts
    /// sends this, so that the time of day is kept too.
    pub starts_at: String,
    /// The moment it finishes, as it is kept, written as `starts_at` is.
    pub finishes_at: String,
    /// The format, by its name.
    pub format: String,
    /// Whether a test in its format may be put in a group.
    pub has_groups: bool,
    /// The sport, by its code.
    pub sport: String,
    /// The country, by its code.
    pub country: String,
    /// The region, by its code, or nothing where the tournament is in none.
    pub region: Option<String>,
    /// What is said beneath its name, in Markdown, or nothing.
    pub subtitle: Option<String>,
    /// Whether a test level on matches is drawn.
    pub level_tests_drawn: bool,
    /// Whether it is a national event.
    pub national: bool,
    /// Whether it is an international event.
    pub international: bool,
}

impl Query for TournamentToChange {
    type Answer = ChangingTournament;
}

/// What asking for a tournament to change is done by.
pub struct TournamentToChangeHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentToChangeHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentToChangeHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentToChangeHandler<E> {
    /// Answering with the tournaments kept in `tournaments`, found by `addresses`, to the accounts
    /// kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            addresses,
            accounts,
        }
    }
}

// The day `moment` falls on in UTC, which is where a tournament's days are kept, written as a form
// writes a day: "2026-10-03".
fn day_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

/// The tournament as it is now, to whoever may change it. Only a tournament's managers, and an
/// administrator, can change it, so anybody else is refused with `Tournament.NotAManager` rather
/// than shown a form they cannot use; an archived tournament can only be restored, and is refused
/// with `Tournament.Archived`, asked second so that somebody with no part in a tournament is not
/// told whether it is archived; and an address no tournament of the website asked has been found at
/// is refused as updating one there is not is, with `UpdateTournament.NoSuchTournament`.
///
/// The reader's account is read only to know how it asks: a forgotten account is not refused, as
/// `asked_by` would refuse it, and asks by its id, so one that managed the tournament is answered.
/// Its session is ended as it is forgotten, so only a request that raced the forgetting comes here
/// as one.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentToChangeHandler<E> {
    type Query = TournamentToChange;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::address`, `Tournament::country`,
    /// `Tournament::finishes`, `Tournament::format`, `Tournament::international`,
    /// `Tournament::level_tests_drawn`, `Tournament::name`, `Tournament::national`,
    /// `Tournament::region`, `Tournament::sport`, `Tournament::starts` or `Tournament::subtitle`
    /// does, and each says why it does not.
    async fn handle(&self, query: &TournamentToChange) -> Result<ChangingTournament, Failure> {
        let tournament = tournament_of_website_at(
            &self.tournaments,
            &*self.addresses,
            &query.website,
            &query.address,
            "UpdateTournament.NoSuchTournament",
        )
        .await?;
        as_changed_by(&self.accounts, &query.account, &tournament).await
    }
}

/// The tournament with the id `tournament`, as the account the reader is signed in to would change
/// it: what an app asks, since it names a tournament by its id rather than by an address. It names
/// that account and never one the reader chose.
#[derive(Debug)]
pub struct TournamentToChangeById {
    /// The account the reader is signed in to, from the session or a key, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

impl Query for TournamentToChangeById {
    type Answer = ChangingTournament;
}

/// What asking for a tournament to change by its id is done by.
pub struct TournamentToChangeByIdHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentToChangeByIdHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentToChangeByIdHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentToChangeByIdHandler<E> {
    /// Answering with the tournaments kept in `tournaments`, to the accounts kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
        }
    }
}

/// The tournament as it is now, to whoever may change it, refused as asking for it by its address
/// refuses it: an id no tournament has with `UpdateTournament.NoSuchTournament`, as updating it
/// would be, and what is no tournament's id with the code reading it gave.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentToChangeByIdHandler<E> {
    type Query = TournamentToChangeById;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice, as asking for it by its address says.
    async fn handle(&self, query: &TournamentToChangeById) -> Result<ChangingTournament, Failure> {
        let tournament = tournament_for(
            &self.tournaments,
            &query.tournament,
            "UpdateTournament.NoSuchTournament",
        )
        .await?;
        as_changed_by(&self.accounts, &query.account, &tournament).await
    }
}

// The tournament as a form to change it begins, to the account written as `account`, which is
// refused unless it may change it. The account is read only to know how it asks, as the handlers
// say.
async fn as_changed_by<E: EventStore<Event = Event>>(
    accounts: &AggregateRepository<AccountState, E>,
    account: &str,
    tournament: &Tournament,
) -> Result<ChangingTournament, Failure> {
    let id = AccountId::from_str(account).map_err(|failure| {
        Refused::new(failure.code(), "The account asking is not an account's id.")
    })?;
    let reader = match accounts.load(&id).await? {
        Some(account) => account.asker(),
        None => Asker::Account(id),
    };
    refuse_unless_it_may_be_changed(tournament, &reader)?;
    Ok(ChangingTournament {
        id: tournament.id().value().to_owned(),
        address: tournament.address().to_string(),
        name: tournament.name().to_string(),
        starts: day_of(tournament.starts()),
        finishes: day_of(tournament.finishes()),
        starts_at: tournament.starts().to_iso_string(),
        finishes_at: tournament.finishes().to_iso_string(),
        format: tournament.format().name().to_owned(),
        has_groups: tournament.format().has_groups(),
        sport: tournament.sport().code().to_owned(),
        country: tournament.country().code().to_owned(),
        region: tournament.region().map(|region| region.code().to_owned()),
        subtitle: tournament
            .subtitle()
            .map(|subtitle| subtitle.markdown().to_owned()),
        level_tests_drawn: tournament.level_tests_drawn(),
        national: tournament.national(),
        international: tournament.international(),
    })
}
