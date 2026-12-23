//! Forgetting an account with the link that was sent to confirm it, signed in to the same account:
//! its name and email address replaced for good. It cannot be undone, which is why it is asked for
//! twice over.
//!
//! It answers with the account forgotten, so that whoever asked can end every session it has.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::operations::accounts::forgetting::forgetting_links::{
    ForgettingLinkJudged, worth_of_forgetting_link,
};
use crate::operations::accounts::roles::role_operations::AccountsByRole;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

/// Forgetting the account the reader is signed in to, with `link`.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct ForgetAccount {
    stamp: Stamp,
    /// What the link carries.
    pub link: String,
    /// The account the reader is signed in to, as its id is written.
    pub reader: String,
}

impl std::fmt::Debug for ForgetAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ForgetAccount")
            .field("stamp", &self.stamp)
            .field("reader", &self.reader)
            .finish_non_exhaustive()
    }
}

impl ForgetAccount {
    /// A forgetting, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        link: impl Into<String>,
        reader: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            link: link.into(),
            reader: reader.into(),
        }
    }
}

impl Command for ForgetAccount {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What forgetting is done by.
pub struct ForgetAccountHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
    by_role: Arc<dyn AccountsByRole>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ForgetAccountHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ForgetAccountHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ForgetAccountHandler<E> {
    /// Forgetting `accounts`, with links `links` reads, the administrators found in `by_role`.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        links: Arc<dyn Links>,
        by_role: Arc<dyn AccountsByRole>,
    ) -> Self {
        Self {
            accounts,
            links,
            by_role,
        }
    }
}

/// Forgetting the account its link was sent for. Every way the link is worth nothing is refused
/// with `Link.NoLongerWorks`, and the site's last administrator with
/// `ForgetAccount.LastAdministrator`, since nobody could then give the role again.
///
/// The administrators are held before anything is judged, so that the last two forgetting
/// themselves at once take turns: the second waits, and then finds itself the last.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ForgetAccountHandler<E> {
    type Command = ForgetAccount;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` or `Links::read` does, as each says an implementation may.
    /// Otherwise never in practice: only where `Account::forget` does, and it says why it does not.
    async fn handle(&self, command: &ForgetAccount) -> Result<AccountId, Failure> {
        let reader = AccountId::from_str(&command.reader).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let administrators = self.by_role.hold_every(Role::Administrator).await?;
        let judged = worth_of_forgetting_link(
            self.links.as_ref(),
            &self.accounts,
            &command.link,
            &reader,
            command.stamp().requested_at(),
            &administrators,
        )
        .await?;
        let mut account = match judged {
            ForgettingLinkJudged::Works(account) => *account,
            ForgettingLinkJudged::LastAdministrator => {
                return Err(Box::new(Refused::new(
                    "ForgetAccount.LastAdministrator",
                    "The site's last administrator cannot be forgotten.",
                )));
            }
            ForgettingLinkJudged::NoLongerWorks => {
                return Err(Box::new(Refused::new(
                    "Link.NoLongerWorks",
                    "The link cannot forget this reader's account.",
                )));
            }
        };
        account.forget(command.stamp().requested_at());
        self.accounts.save(&mut account).await?;
        Ok(reader)
    }
}
