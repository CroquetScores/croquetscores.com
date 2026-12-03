//! What every operation on a tournament shares: who asks, where tournaments are found, and making
//! what a request carries into what the tournament is given.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{
    Tournament, TournamentDetails, TournamentId, TournamentState,
};
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_name::TournamentName;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::email_queue::EmailQueue;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::moments::moment_written;

/// Where tournaments are found. Every address a tournament has ever been found at is kept, since
/// an old address still leads to its tournament and must not be given to another.
#[async_trait]
pub trait TournamentAddresses: Send + Sync + 'static {
    /// Every address in `year` and `sport` that a tournament other than `tournament` has ever been
    /// found at, written as "2026/ac/spring-open". Every one in a year and a sport rather than
    /// asked one at a time, because the tournament asks of them as it decides, and it decides
    /// without waiting.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn taken_in(
        &self,
        year: i64,
        sport: Sport,
        tournament: &TournamentId,
    ) -> Result<HashSet<String>, Failure>;
}

/// What the operations that change what a tournament is are done with: creating and updating,
/// which ask of its addresses and tell the administrator of it.
pub struct TournamentsWith<E: EventStore<Event = Event>> {
    /// Where tournaments are kept.
    pub tournaments: Arc<AggregateRepository<TournamentState, E>>,
    /// Where accounts are kept, for the account asking.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// Every address a tournament has been found at.
    pub addresses: Arc<dyn TournamentAddresses>,
    /// Where the administrator's emails are queued.
    pub queue: Arc<dyn EmailQueue>,
    /// Who is told of a national or an international tournament, and of one whose name suggests
    /// it was only a test.
    pub administrator_email_address: String,
}

// By hand, since deriving it would ask the event store to be cloned as well, and only the handles
// to it are.
impl<E: EventStore<Event = Event>> Clone for TournamentsWith<E> {
    fn clone(&self) -> Self {
        Self {
            tournaments: Arc::clone(&self.tournaments),
            accounts: Arc::clone(&self.accounts),
            addresses: Arc::clone(&self.addresses),
            queue: Arc::clone(&self.queue),
            administrator_email_address: self.administrator_email_address.clone(),
        }
    }
}

/// What a request says a tournament is, as it was typed.
#[derive(Debug, Clone, Default)]
pub struct TournamentRequest {
    /// What it is to be called.
    pub name: String,
    /// When it starts and finishes, each in the web's standard form of a date
    /// (`moments::moment_written`).
    pub starts: String,
    /// See `starts`.
    pub finishes: String,
    /// How it is to be played, by the format's name.
    pub format: String,
    /// What it is to be played at, by the sport's code.
    pub sport: String,
    /// The country's code.
    pub country: String,
    /// The code of one of the country's regions, if any.
    pub region: Option<String>,
    /// What is said beneath its name, if anything.
    pub subtitle: Option<String>,
    /// Whether a test level on matches is drawn, where that is said.
    pub level_tests_drawn: Option<bool>,
    /// Whether it is a national event, where that is said.
    pub national: Option<bool>,
    /// Whether it is an international event, where that is said.
    pub international: Option<bool>,
}

/// The account `written`, which asks, as it asks (`Account::asker`): known to be an administrator
/// while it holds the role, so that a tournament lets it through as one of its managers.
///
/// # Errors
///
/// `Account.Forgotten` where it is forgotten: a session is ended when its account is forgotten, so
/// this is a request that raced the forgetting. One written as no account's id is a mistake in
/// whatever asked, and is refused as one. An account with no events is something else having gone
/// wrong, since the session names it, and is a failure with no code a page would show.
pub async fn asked_by<E: EventStore<Event = Event>>(
    accounts: &AggregateRepository<AccountState, E>,
    written: &str,
) -> Result<Asker, Failure> {
    let id = AccountId::read(written).map_err(|failure| {
        Refused::new(failure.code(), "The account asking is not an account's id.")
    })?;
    let account = accounts
        .load(&id)
        .await?
        .ok_or_else(|| format!("The account {written} has no events."))?;
    if account.forgotten() {
        return Err(Box::new(Refused::new(
            "Account.Forgotten",
            "The account is forgotten.",
        )));
    }
    Ok(account.asker())
}

/// The tournament `written`, as its id is written, which the web layer says from the address it was
/// asked at.
///
/// # Errors
///
/// `no_such_tournament`, the operation's own code, where no tournament has that id, rather than
/// taking it as a new one. One written as no tournament's id is refused with the id's own code.
pub async fn tournament_for<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    written: &str,
    no_such_tournament: &'static str,
) -> Result<Tournament, Failure> {
    let id = TournamentId::read(written).map_err(|failure| {
        Refused::new(
            failure.code(),
            "The tournament asked about is not a tournament's id.",
        )
    })?;
    tournaments.load(&id).await?.ok_or_else(|| {
        Box::new(Refused::new(
            no_such_tournament,
            "There is no such tournament.",
        )) as Failure
    })
}

/// What a request says a tournament is, made into what the tournament is given. Held here, since
/// the tournament is lent what it is given and keeps none of it.
#[derive(Debug)]
pub struct DetailsGiven {
    name: TournamentName,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    format: TournamentFormat,
    sport: Sport,
    country: &'static Country,
    region: Option<String>,
    subtitle: Option<TournamentSubtitle>,
    level_tests_drawn: Option<bool>,
    national: Option<bool>,
    international: Option<bool>,
}

impl DetailsGiven {
    /// What `request` says, made into the values it names.
    ///
    /// # Errors
    ///
    /// The first rule a value breaks, which the validator refused it for before it got here, so
    /// that a request that reaches the handler breaks none.
    pub fn from(request: &TournamentRequest) -> Result<Self, Failure> {
        Ok(Self {
            name: TournamentName::from(&request.name).map_err(|broken| broken.code().as_str())?,
            starts: moment_written(&request.starts).map_err(|broken| broken.code())?,
            finishes: moment_written(&request.finishes).map_err(|broken| broken.code())?,
            format: TournamentFormat::from(&request.format)
                .map_err(|broken| broken.code().as_str())?,
            sport: Sport::from(&request.sport).map_err(|broken| broken.code().as_str())?,
            country: Countries::there_are()
                .find(&request.country)
                .ok_or_else(|| format!("There is no country {}.", request.country))?,
            region: request.region.clone(),
            subtitle: request
                .subtitle
                .as_deref()
                .map(TournamentSubtitle::from)
                .transpose()
                .map_err(|broken| broken.code().as_str())?
                .flatten(),
            level_tests_drawn: request.level_tests_drawn,
            national: request.national,
            international: request.international,
        })
    }

    /// What the tournament is given.
    #[must_use]
    pub fn details(&self) -> TournamentDetails<'_> {
        TournamentDetails {
            name: &self.name,
            starts: self.starts,
            finishes: self.finishes,
            format: self.format,
            sport: self.sport,
            country: self.country,
            region: self.region.as_deref(),
            subtitle: self.subtitle.as_ref(),
            level_tests_drawn: self.level_tests_drawn,
            national: self.national,
            international: self.international,
        }
    }
}

/// Every address taken from a tournament that is to be as `given` says: every address in its
/// year and its sport that a tournament other than `tournament` has ever been found at, for the
/// tournament to ask of as it decides.
///
/// # Errors
///
/// The read model's own failure.
pub async fn taken_for(
    addresses: &dyn TournamentAddresses,
    given: &DetailsGiven,
    tournament: &TournamentId,
) -> Result<HashSet<String>, Failure> {
    addresses
        .taken_in(
            TournamentAddress::year_of(given.starts),
            given.sport,
            tournament,
        )
        .await
}

// The rule `made` broke, as the field `field`, or nothing where it broke none: a value is asked
// about by being made, which tells the first rule it breaks.
fn broken_as<T>(field: &'static str, made: Result<T, &'static str>) -> Vec<BrokenRule> {
    match made {
        Ok(_) => Vec::new(),
        Err(code) => vec![BrokenRule {
            code,
            fields: vec![field],
        }],
    }
}

/// Every rule `request` breaks of its values' own, in the order a form asks them. The country is
/// found among the countries there are, and one there is not breaks `no_such_country`, the
/// operation's own code for it.
#[must_use]
pub fn broken_by_tournament(
    request: &TournamentRequest,
    no_such_country: &'static str,
) -> Vec<BrokenRule> {
    let mut broken = Vec::new();
    broken.extend(broken_as(
        "name",
        TournamentName::from(&request.name).map_err(|broken| broken.code().as_str()),
    ));
    broken.extend(broken_as(
        "starts",
        moment_written(&request.starts).map_err(|broken| broken.code()),
    ));
    broken.extend(broken_as(
        "finishes",
        moment_written(&request.finishes).map_err(|broken| broken.code()),
    ));
    broken.extend(broken_as(
        "format",
        TournamentFormat::from(&request.format).map_err(|broken| broken.code().as_str()),
    ));
    broken.extend(broken_as(
        "sport",
        Sport::from(&request.sport).map_err(|broken| broken.code().as_str()),
    ));
    if Countries::there_are().find(&request.country).is_none() {
        broken.push(BrokenRule {
            code: no_such_country,
            fields: vec!["country"],
        });
    }
    if let Some(subtitle) = &request.subtitle {
        broken.extend(broken_as(
            "subtitle",
            TournamentSubtitle::from(subtitle).map_err(|broken| broken.code().as_str()),
        ));
    }
    broken
}
