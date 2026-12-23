//! Taking away a tournament's national or international status, as an administrator judges it
//! neither, and telling its managers so (`remove_notable_status.feature`).

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{TournamentDetails, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::itself::tournament_operations::{
    TournamentAddresses, asked_by, taken_for, tournament_for,
};
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::events::event_store::EventStore;

/// Taking away a tournament's national or international status. It names the account the reader is
/// signed in to, and the tournament by its id. Only an administrator can ask: anybody else is
/// refused with `Account.NotAnAdministrator`.
#[derive(Debug)]
pub struct RemoveNotableStatus {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

impl RemoveNotableStatus {
    /// A removing of a tournament's status, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
        }
    }
}

impl Command for RemoveNotableStatus {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What removing a tournament's status is done by.
pub struct RemoveNotableStatusHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    queue: Arc<dyn EmailQueue>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RemoveNotableStatusHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveNotableStatusHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RemoveNotableStatusHandler<E> {
    /// Changing the tournaments kept in `tournaments`, as the administrators among `accounts` ask,
    /// with the addresses taken found by `addresses`, and emailing their managers through `queue`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        queue: Arc<dyn EmailQueue>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            addresses,
            queue,
        }
    }
}

/// The tournament is changed as an update would change it, with everything else said again as it
/// is, so that nothing but the status is different afterwards. The emails are queued in the
/// transaction that keeps the change, so that they go if and only if it is kept, and in English
/// whatever language the manager reads the site in: they are the administrator's own words, and
/// the administrator writes English.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RemoveNotableStatusHandler<E> {
    type Command = RemoveNotableStatus;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `EventStore::append_events` does, as each says an
    /// implementation may. Otherwise never in practice: only where `Account::email_address`,
    /// `Tournament::address`, `Tournament::country`, `Tournament::finishes`, `Tournament::format`,
    /// `Tournament::international`, `Tournament::level_tests_drawn`, `Tournament::name`,
    /// `Tournament::national`, `Tournament::region`, `Tournament::sport`, `Tournament::starts`,
    /// `Tournament::subtitle`, `Tournament::website` or `Tournament::update` does, and each says
    /// why it does not.
    async fn handle(&self, command: &RemoveNotableStatus) -> Result<(), Failure> {
        // Asked before the tournament is looked for, so that a reader who is not an administrator
        // is told nothing of which tournaments there are.
        administrator_asking(&self.accounts, &command.account).await?;
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "RemoveNotableStatus.NoSuchTournament",
        )
        .await?;
        // Neither: nothing to take away, and nobody to tell it of. Asked before the tournament is
        // changed, so that one archived is refused only where there is a status to take away.
        let kind = if tournament.international() {
            "Email.InternationalStatusRemoved"
        } else if tournament.national() {
            "Email.NationalStatusRemoved"
        } else {
            return Ok(());
        };
        // Everything the tournament is, held apart from it, since it is lent to the tournament
        // while the tournament changes.
        let name = tournament.name().clone();
        let country = tournament.country().clone();
        let region = tournament.region().map(|region| region.code().to_owned());
        let subtitle = tournament.subtitle().cloned();
        let details = TournamentDetails {
            name: &name,
            starts: tournament.starts(),
            finishes: tournament.finishes(),
            format: tournament.format(),
            sport: tournament.sport(),
            country: &country,
            region: region.as_deref(),
            subtitle: subtitle.as_ref(),
            level_tests_drawn: Some(tournament.level_tests_drawn()),
            national: Some(false),
            international: Some(false),
        };
        let taken = taken_for(self.addresses.as_ref(), &details, tournament.id()).await?;
        let at = command.stamp().requested_at();
        tournament
            .update(
                &details,
                &|address| taken.contains(&address.to_string()),
                &by,
                at,
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        // The status is taken away on a try website all the same, so that the tournament is the
        // same on every website, but its managers are not written to: nobody there was told it was
        // judged notable, as on any other website.
        if tournament.website().is_try() {
            return Ok(());
        }
        for manager in tournament.managers() {
            // A manager with no events is passed over, as deleting a tournament passes one over.
            let Some(account) = self.accounts.load(manager).await? else {
                continue;
            };
            // A forgotten account has no address to write to, and nobody to read it.
            if account.forgotten() {
                continue;
            }
            self.queue
                .queue(EmailToQueue {
                    kind: kind.to_owned(),
                    to: account.email_address().to_string(),
                    account: Some(manager.clone()),
                    reply_to: None,
                    language: "en".to_owned(),
                    website: tournament.website().host().to_owned(),
                    fill: BTreeMap::from([
                        ("tournament".to_owned(), tournament.name().to_string()),
                        ("address".to_owned(), tournament.address().to_string()),
                    ]),
                    link_works_until: None,
                    queued_at: at,
                })
                .await?;
        }
        Ok(())
    }
}
