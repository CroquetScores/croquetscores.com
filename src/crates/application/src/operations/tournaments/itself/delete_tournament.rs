//! Deleting a test tournament, as an administrator judges it: telling its managers so in words the
//! administrator wrote, and archiving it where that is asked.
//!
//! "Deleting" is the administrator's word for it. Nothing the site keeps is ever deleted, since its
//! events are read-only, so what is done to the tournament is archiving it, which can be put back.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::events::event_store::EventStore;

/// Deleting a test tournament. Only an administrator can ask: anybody else is refused with
/// `Account.NotAnAdministrator`.
#[derive(Debug)]
pub struct DeleteTournament {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the managers are told, as it was typed.
    pub message: String,
    /// Whether the tournament is archived as well as its managers told.
    pub archive: bool,
}

impl DeleteTournament {
    /// A deleting of a tournament, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        message: impl Into<String>,
        archive: bool,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            message: message.into(),
            archive,
        }
    }
}

impl Command for DeleteTournament {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What deleting a tournament is done by.
pub struct DeleteTournamentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    queue: Arc<dyn EmailQueue>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for DeleteTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> DeleteTournamentHandler<E> {
    /// Deleting the tournaments kept in `tournaments`, as the accounts kept in `accounts` ask, and
    /// emailing their managers through `queue`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        queue: Arc<dyn EmailQueue>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            queue,
        }
    }
}

/// Emailing each of the tournament's managers what the administrator wrote, and archiving it where
/// that is asked. The emails are queued in the transaction that keeps the archiving, so that they
/// go if and only if it is kept, and in English whatever language the manager reads the site in:
/// they are the administrator's own words, and the administrator writes English. A try website is
/// where such tournaments are made, so its managers are emailed there too.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for DeleteTournamentHandler<E> {
    type Command = DeleteTournament;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `EventStore::append_events` does, as each says an
    /// implementation may. Otherwise never in practice: only where `Account::email_address`,
    /// `Tournament::name`, `Tournament::website` or `Tournament::archive` does, and each says why
    /// it does not.
    async fn handle(&self, command: &DeleteTournament) -> Result<(), Failure> {
        // Asked before anything else is looked at, so that a reader who is not an administrator is
        // told nothing of which tournaments there are.
        administrator_asking(&self.accounts, &command.account).await?;
        // An email with nothing in it would only puzzle its readers, and sending one means the box
        // was cleared by accident.
        let message = command.message.trim();
        if message.is_empty() {
            return Err(Box::new(Refused::new(
                "DeleteTournament.MessageMissing",
                "Nothing was said to the managers.",
            )));
        }
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "DeleteTournament.NoSuchTournament",
        )
        .await?;
        let at = command.stamp().requested_at();
        if command.archive {
            // Asked as the account is known to the tournament, which is as an administrator, who
            // may archive any tournament.
            let by = asked_by(&self.accounts, &command.account).await?;
            tournament.archive(&by, at).map_err(as_refusal)?;
            self.tournaments.save(&mut tournament).await?;
        }
        for manager in tournament.managers() {
            // A manager with no events is passed over: one manager's account being lost is no
            // reason to keep the others from being told, and what lost it is not this request's
            // to mend.
            let Some(account) = self.accounts.load(manager).await? else {
                continue;
            };
            // A forgotten account has no address to write to, and nobody to read it. Asked here
            // although the queue over Postgres drops an email to an account whose key is gone,
            // since that is the one queue's doing and not what every queue promises.
            if account.forgotten() {
                continue;
            }
            self.queue
                .queue(EmailToQueue {
                    kind: "Email.TournamentDeleted".to_owned(),
                    to: account.email_address().to_string(),
                    account: Some(manager.clone()),
                    reply_to: None,
                    language: "en".to_owned(),
                    website: tournament.website().host().to_owned(),
                    fill: BTreeMap::from([
                        ("tournament".to_owned(), tournament.name().to_string()),
                        ("message".to_owned(), message.to_owned()),
                    ]),
                    link_works_until: None,
                    queued_at: at,
                })
                .await?;
        }
        Ok(())
    }
}
