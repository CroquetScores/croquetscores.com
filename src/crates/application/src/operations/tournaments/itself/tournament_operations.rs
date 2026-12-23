//! What every operation on a tournament shares: who asks, where tournaments are found, and making
//! what a request carries into what the tournament is given.

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::{ReadOnlyDate, ReadOnlyDateError};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{
    Tournament, TournamentDetails, TournamentError, TournamentId, TournamentState,
};
use croquetscores_domain::tournaments::value_objects::comment_text::CommentText;
use croquetscores_domain::tournaments::value_objects::commentary_title::CommentaryTitle;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_name::TournamentName;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::failure::{Failure, as_refusal};
use crate::moments::moment_written;
use crate::operations::accounts::profile::accounts_by_address::FindsConfirmedAccountByAddress;
use crate::ports::email::email_queue::EmailQueue;
use crate::ports::events::event_store::EventStore;

/// Where tournaments are found. Every address a tournament has ever been found at is kept, since
/// an old address still leads to its tournament and must not be given to another.
#[async_trait]
pub trait TournamentAddresses: Send + Sync + 'static {
    /// The tournament found at `address`, written as "2026/ac/spring-open", now or before, or
    /// nothing where no tournament has ever been found there.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn tournament_at(&self, address: &str) -> Result<Option<TournamentId>, Failure>;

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

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentsWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsWith")
            .finish_non_exhaustive()
    }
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
    let id = AccountId::from_str(written).map_err(|failure| {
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
    let id = TournamentId::from_str(written).map_err(|failure| {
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

/// That `by` may change `tournament`, asked once the tournament is found and before anything else
/// the operation was asked: one of its managers, or an administrator, and the tournament not
/// archived. Refused as the tournament itself refuses, with its own codes, which it asks again of
/// whatever is done; asked here first so that somebody who may not ask learns nothing else from
/// what they asked, such as whether an address they typed has an account.
///
/// # Errors
///
/// `Tournament.NotAManager`, then `Tournament.Archived`.
pub fn refuse_unless_it_may_be_changed(tournament: &Tournament, by: &Asker) -> Result<(), Failure> {
    if !tournament.may_manage(by) {
        return Err(as_refusal(TournamentError::NotAManager).into());
    }
    if tournament.archived() {
        return Err(as_refusal(TournamentError::Archived).into());
    }
    Ok(())
}

/// Refuses `by` unless they manage `tournament` or score it: what a scorer does, entering scores,
/// needs the competitions' players and games as a manager's does, so both are let in to them.
///
/// # Errors
///
/// `Tournament.NotAManagerOrScorer` for anybody who does neither.
pub fn refuse_unless_managed_or_scored_by(
    tournament: &Tournament,
    by: &Asker,
) -> Result<(), Failure> {
    if !tournament.may_manage(by) && !tournament.scores(by.account()) {
        return Err(Box::new(Refused::new(
            "Tournament.NotAManagerOrScorer",
            "Only a manager or a scorer of the tournament can ask for this.",
        )));
    }
    Ok(())
}

/// The account `written` as it asks, for a page that is shown rather than a change that is made:
/// not refused for being forgotten or for having no events, as `asked_by` refuses, since a page
/// refuses by what the tournament says of whoever reads it, and an account that holds nothing asks
/// as nothing more than its id.
///
/// # Errors
///
/// One written as no account's id is a mistake in whatever asked, and is refused with the id's own
/// code.
pub async fn reader_as<E: EventStore<Event = Event>>(
    accounts: &AggregateRepository<AccountState, E>,
    written: &str,
) -> Result<Asker, Failure> {
    let id = AccountId::from_str(written).map_err(|failure| {
        Refused::new(failure.code(), "The account asking is not an account's id.")
    })?;
    Ok(accounts
        .load(&id)
        .await?
        .map_or(Asker::Account(id), |account| account.asker()))
}

/// The tournament of `website` found at `address`, written as "2026/ac/spring-open", now or before.
/// The pages a manager or a scorer reads are asked for by the address they are read at, and one
/// that has moved on still leads to its tournament.
///
/// # Errors
///
/// `UpdateTournament.NoSuchTournament` where no tournament of `website` has been found there, as
/// changing one that is not there is refused: see `tournament_of_website_at`.
pub async fn tournament_at_address<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    addresses: &dyn TournamentAddresses,
    website: &str,
    address: &str,
) -> Result<Tournament, Failure> {
    tournament_of_website_at(
        tournaments,
        addresses,
        website,
        address,
        "UpdateTournament.NoSuchTournament",
    )
    .await
}

/// The tournament of `website` found at `address`, written as "2026/ac/spring-open", now or before.
///
/// A tournament belongs to the website it was made on, and is found on that website alone, as its
/// public pages are (`tournament_of_page`): one of another website is refused as an address with
/// no tournament is, whoever asks, so that nothing is told of it and nothing asked on one website
/// goes on to change the other's.
///
/// # Errors
///
/// `no_such_tournament` where no tournament has been found at the address, or the one found is
/// another website's; the website's own code where `website` is no website's; and the read model's
/// and the store's own failure.
pub async fn tournament_of_website_at<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    addresses: &dyn TournamentAddresses,
    website: &str,
    address: &str,
    no_such_tournament: &'static str,
) -> Result<Tournament, Failure> {
    let refused = || -> Failure {
        Box::new(Refused::new(
            no_such_tournament,
            "No tournament has been found at that address.",
        ))
    };
    let found = match addresses.tournament_at(address).await? {
        Some(id) => tournaments.load(&id).await?,
        None => None,
    };
    let tournament = found.ok_or_else(refused)?;
    // Read only once a tournament is found, as the public pages read it, so that an address no
    // tournament has is refused as that whatever website asked.
    let asked = Website::from_str(website).map_err(as_refusal)?;
    if tournament.website() != asked {
        return Err(refused());
    }
    Ok(tournament)
}

/// Refuses `tournament` where it is archived, since the only thing to be done to one is to restore
/// it. The pages ask it after who may see them, so that is the first refusal a reader who may not
/// is given.
///
/// # Errors
///
/// `Tournament.Archived`.
pub fn unless_archived(tournament: &Tournament) -> Result<(), Failure> {
    if tournament.archived() {
        return Err(as_refusal(TournamentError::Archived).into());
    }
    Ok(())
}

/// The tournament `written`, once `account` is known to be asking and to manage it,
/// as one of its managers or an administrator does: refused as the tournament refuses whoever may
/// not. An archived tournament is answered all the same, since reading what it was is not changing
/// it.
///
/// # Errors
///
/// As `asked_by` and `tournament_for`, with `no_such_tournament` for a tournament there is not, and
/// `Tournament.NotAManager` for anybody else.
pub async fn managed_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    account: &str,
    written: &str,
    no_such_tournament: &'static str,
) -> Result<Tournament, Failure> {
    let by = asked_by(accounts, account).await?;
    let tournament = tournament_for(tournaments, written, no_such_tournament).await?;
    if !tournament.may_manage(&by) {
        return Err(as_refusal(TournamentError::NotAManager).into());
    }
    Ok(tournament)
}

/// The tournament `written`, once `account` is known to be asking and to manage it, or to ask as a
/// world ranking officer of its sport, who may change any of its players' world ranking names and
/// so is shown what finds them, as listing its teams does: refused as a manager's list is
/// otherwise, by the same code.
///
/// # Errors
///
/// As `asked_by` and `tournament_for`, with `no_such_tournament` for a tournament there is not, and
/// `Tournament.NotAManager` for anybody else.
///
/// # Panics
///
/// Never in practice: only where `Tournament::may_change_world_ranking_names` does, and it says why
/// it does not.
pub async fn managed_or_ranked_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    account: &str,
    written: &str,
    no_such_tournament: &'static str,
) -> Result<Tournament, Failure> {
    let by = asked_by(accounts, account).await?;
    let tournament = tournament_for(tournaments, written, no_such_tournament).await?;
    if !tournament.may_change_world_ranking_names(&by) {
        return Err(Box::new(Refused::new(
            TournamentError::NotAManager.code(),
            "Only a manager or a world ranking officer can ask for this.",
        )));
    }
    Ok(tournament)
}

/// The tournament `written`, once `account` is known to be asking and to manage it, or to write to
/// its managers as an administrator or a world ranking officer of its sport does.
#[derive(Debug)]
pub struct ManagedOrWrittenTo {
    /// Who asks.
    pub by: Asker,
    /// The tournament.
    pub tournament: Tournament,
    /// Whether it may change the tournament's managers, as a manager and an administrator may
    /// while the tournament is not archived: an archived tournament can only be restored.
    pub may_change: bool,
    /// Whether it may write to the managers, as an administrator and a world ranking officer of
    /// the tournament's sport may.
    pub may_write: bool,
}

/// The tournament `written`, and what `account` may do with its managers, once it is known to be
/// asking and to manage it or write to its managers: refused as a manager's list is otherwise.
///
/// # Errors
///
/// As `asked_by` and `tournament_for`, with `no_such_tournament` for a tournament there is not, and
/// `Tournament.NotAManager` for anybody else.
///
/// # Panics
///
/// Never in practice: only where `Tournament::may_write_to_managers` does, and it says why it does
/// not.
pub async fn managed_or_written_to_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    account: &str,
    written: &str,
    no_such_tournament: &'static str,
) -> Result<ManagedOrWrittenTo, Failure> {
    let by = asked_by(accounts, account).await?;
    let tournament = tournament_for(tournaments, written, no_such_tournament).await?;
    let may_change = tournament.may_manage(&by) && !tournament.archived();
    let may_write = tournament.may_write_to_managers(&by);
    if !tournament.may_manage(&by) && !may_write {
        return Err(Box::new(Refused::new(
            TournamentError::NotAManager.code(),
            "Only a manager of the tournament, an administrator or a world ranking officer of its sport can ask for this.",
        )));
    }
    Ok(ManagedOrWrittenTo {
        by,
        tournament,
        may_change,
        may_write,
    })
}

/// Each of `ids` with its account, in the order given. A forgotten account is left out, since no
/// list answers one unless it is expressly asked to, and its name could not be read in any case;
/// so is one with no events, which there is nothing to answer of. One never confirmed has no name
/// to answer it by, which is for whoever lists them to leave out.
///
/// # Errors
///
/// Where accounts are kept's own failure.
pub async fn accounts_of<E: EventStore<Event = Event>>(
    accounts: &AggregateRepository<AccountState, E>,
    ids: &[AccountId],
) -> Result<Vec<Account>, Failure> {
    let mut found = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(account) = accounts.load(id).await?
            && !account.forgotten()
        {
            found.push(account);
        }
    }
    Ok(found)
}

/// The account at `written`, an email address as it was typed, where it can be given a part in a
/// tournament: one found there, confirmed, and not forgotten. Found where accounts are found by
/// their address, and asked again of the account as it is now, so that one forgotten since it was
/// found, or one the read model is out of step with, is refused as one that cannot be given a part
/// rather than given one.
///
/// # Errors
///
/// `no_such_account`, the operation's own code, where there is no such account, whatever the
/// reason, so that whoever asks learns no more about somebody else's address than that it cannot be
/// given what they asked. The first rule the address breaks, which the validator refused it for
/// before it got here (`broken_by_email_address`).
pub async fn account_that_can_be_given<E: EventStore<Event = Event>>(
    by_address: &dyn FindsConfirmedAccountByAddress,
    accounts: &AggregateRepository<AccountState, E>,
    written: &str,
    no_such_account: &'static str,
) -> Result<AccountId, Failure> {
    let no_such = || -> Failure {
        Box::new(Refused::new(
            no_such_account,
            "The address has no account that can be given a part in the tournament.",
        ))
    };
    let address = EmailAddress::new(written).map_err(as_refusal)?;
    let found = by_address
        .find_confirmed(&address)
        .await?
        .ok_or_else(no_such)?;
    accounts
        .load(&found)
        .await?
        .filter(|account| account.confirmed() && !account.forgotten())
        .ok_or_else(no_such)?;
    Ok(found)
}

/// The account `written`, as its id is written, where a request names one chosen from those a
/// tournament has rather than typed.
///
/// # Errors
///
/// The id's own code, where it is written as no account's id: a mistake in whatever asked.
pub fn account_named(written: &str) -> Result<AccountId, Failure> {
    AccountId::from_str(written).map_err(|failure| -> Failure {
        Box::new(Refused::new(
            failure.code(),
            "The account named is not an account's id.",
        ))
    })
}

/// The rule `written` breaks of an email address's, as the field `emailAddress`, or nothing where it
/// breaks none: taken as one is wherever one is typed.
#[must_use]
pub fn broken_by_email_address(written: &str) -> Vec<BrokenRule> {
    broken_as(
        "emailAddress",
        EmailAddress::new(written).map_err(|broken| broken.code().as_str()),
    )
}

/// The rule `written` breaks of what a comment says, as the field `text`, or nothing where it
/// breaks none.
#[must_use]
pub fn broken_by_comment_text(written: &str) -> Vec<BrokenRule> {
    broken_as(
        "text",
        CommentText::new(written).map_err(|broken| broken.code().as_str()),
    )
}

/// The rule `written` breaks of a commentary's title's, as the field `title`, or nothing where it
/// breaks none.
///
/// # Panics
///
/// Never in practice: only where `CommentaryTitle::new` does, and it says why it does not.
#[must_use]
pub fn broken_by_commentary_title(written: &str) -> Vec<BrokenRule> {
    broken_as(
        "title",
        CommentaryTitle::new(written).map_err(|broken| broken.code().as_str()),
    )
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
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`). Otherwise never in practice: only where `TournamentName::new`
    /// or `TournamentSubtitle::new` does, and each says why it does not.
    pub fn new(request: &TournamentRequest) -> Result<Self, Failure> {
        Ok(Self {
            name: TournamentName::new(&request.name).map_err(as_refusal)?,
            starts: moment_written(&request.starts).map_err(as_refusal)?,
            finishes: moment_written(&request.finishes).map_err(as_refusal)?,
            format: TournamentFormat::from_str(&request.format).map_err(as_refusal)?,
            sport: Sport::from_str(&request.sport).map_err(as_refusal)?,
            country: Countries::there_are()
                .find(&request.country)
                .ok_or_else(|| format!("There is no country {}.", request.country))?,
            region: request.region.clone(),
            subtitle: request
                .subtitle
                .as_deref()
                .map(TournamentSubtitle::new)
                .transpose()
                .map_err(as_refusal)?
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

/// Every address taken from a tournament that is to be as `details` says: every address in its
/// year and its sport that a tournament other than `tournament` has ever been found at, for the
/// tournament to ask of as it decides.
///
/// # Errors
///
/// The read model's own failure.
pub async fn taken_for(
    addresses: &dyn TournamentAddresses,
    details: &TournamentDetails<'_>,
    tournament: &TournamentId,
) -> Result<HashSet<String>, Failure> {
    addresses
        .taken_in(
            TournamentAddress::year_of(details.starts),
            details.sport,
            tournament,
        )
        .await
}

// The rule `made` broke, as the field `field`, or nothing where it broke none: a value is asked
// about by being made, which tells the first rule it breaks.
pub(crate) fn broken_as<T>(field: &'static str, made: Result<T, &'static str>) -> Vec<BrokenRule> {
    made.err()
        .into_iter()
        .map(|code| BrokenRule {
            code,
            fields: vec![field.into()],
        })
        .collect()
}

/// Every rule `request` breaks of its values' own, in the order a form asks them. The country is
/// found among the countries there are, and one there is not breaks `no_such_country`, the
/// operation's own code for it.
///
/// # Panics
///
/// Where the domain's tables of countries are not ones that make countries, which is a fault in
/// them (`Countries::there_are`). Otherwise never in practice: only where `TournamentName::new` or
/// `TournamentSubtitle::new` does, and each says why it does not.
#[must_use]
pub fn broken_by_tournament(
    request: &TournamentRequest,
    no_such_country: &'static str,
) -> Vec<BrokenRule> {
    let mut broken = Vec::new();
    broken.extend(broken_as(
        "name",
        TournamentName::new(&request.name).map_err(|broken| broken.code().as_str()),
    ));
    broken.extend(broken_as(
        "starts",
        moment_written(&request.starts).map_err(ReadOnlyDateError::code),
    ));
    broken.extend(broken_as(
        "finishes",
        moment_written(&request.finishes).map_err(ReadOnlyDateError::code),
    ));
    broken.extend(broken_as(
        "format",
        TournamentFormat::from_str(&request.format).map_err(|broken| broken.code().as_str()),
    ));
    broken.extend(broken_as(
        "sport",
        Sport::from_str(&request.sport).map_err(|broken| broken.code().as_str()),
    ));
    if Countries::there_are().find(&request.country).is_none() {
        broken.push(BrokenRule {
            code: no_such_country,
            fields: vec!["country".into()],
        });
    }
    if let Some(subtitle) = &request.subtitle {
        broken.extend(broken_as(
            "subtitle",
            TournamentSubtitle::new(subtitle).map_err(|broken| broken.code().as_str()),
        ));
    }
    broken
}
