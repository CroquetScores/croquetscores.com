//! Moving an account to the address its link was sent to: the link that was followed, the account
//! the reader is signed in to, which has to be the one the link was sent for, and the language and
//! website to tell the old address in and from.
//!
//! It answers with the account moved.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::email_address::moving_links::{
    MovingLinkJudged, worth_of_moving_link,
};
use crate::ports::email::email_address_hasher::EmailAddressHasher;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

// The email the old address is sent once the account has moved, so that an owner who did not move
// it finds out.
const EMAIL_ADDRESS_CHANGED: &str = "Email.EmailAddressChanged";

// What finding accounts by address says when a move would give an address to a second account.
// Named here by its code rather than by the type, which is the read model's own.
const THE_ADDRESS_IS_TAKEN: &str = "AccountsByEmailAddress.AddressTaken";

/// Moving the account the reader is signed in to, with `link`.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct ChangeEmailAddress {
    stamp: Stamp,
    /// What the link carries.
    pub link: String,
    /// The account the reader is signed in to, as its id is written.
    pub reader: String,
    /// The language to tell the old address in: one the site speaks, chosen by the web layer from
    /// what the reader's page is in, and never typed.
    pub language: String,
    /// The host of the website it was asked from.
    pub website: String,
}

impl std::fmt::Debug for ChangeEmailAddress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeEmailAddress")
            .field("stamp", &self.stamp)
            .field("reader", &self.reader)
            .field("language", &self.language)
            .field("website", &self.website)
            .finish_non_exhaustive()
    }
}

impl ChangeEmailAddress {
    /// A move, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        link: impl Into<String>,
        reader: impl Into<String>,
        language: impl Into<String>,
        website: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            link: link.into(),
            reader: reader.into(),
            language: language.into(),
            website: website.into(),
        }
    }
}

impl Command for ChangeEmailAddress {
    type Answer = AccountId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What moving is done by.
pub struct ChangeEmailAddressHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    addresses: Arc<dyn EmailAddressHasher>,
    queue: Arc<dyn EmailQueue>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeEmailAddressHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeEmailAddressHandler")
            .finish_non_exhaustive()
    }
}

/// What moving is done with.
pub struct MovingWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// What hashes the new address, which the account is found by after.
    pub addresses: Arc<dyn EmailAddressHasher>,
    /// Where the email telling the old address waits to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// What reads links.
    pub links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MovingWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("MovingWith").finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeEmailAddressHandler<E> {
    /// Moving, done with `with`.
    #[must_use]
    pub fn new(with: MovingWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            addresses: with.addresses,
            queue: with.queue,
            links: with.links,
        }
    }
}

/// Moving the account the reader is signed in to, to the address its link was sent to.
///
/// The link is judged as the page it opens judged it, and every way it is worth nothing is refused
/// with `Link.NoLongerWorks`. An address given to another account since the asking, by somebody
/// registering it, is refused with `ChangeEmailAddress.Taken`, and nothing moves: whoever confirms
/// has shown they read mail there, so the account there is theirs to know about. Finding accounts
/// by address is what notices, as the move is kept, which is the one place that also notices a
/// move and a registering that arrive at once.
///
/// Once moved, the old address is told, and to where, so that an owner who did not move it finds
/// out while they can still read mail for the account.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeEmailAddressHandler<E> {
    type Command = ChangeEmailAddress;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash`, `EmailQueue::queue`, `EventStore::append_events` or
    /// `Links::read` does, as each says an implementation may. Otherwise never in practice: only
    /// where `Account::email_address` or `Account::change_email_address` does, and each says why it
    /// does not.
    async fn handle(&self, command: &ChangeEmailAddress) -> Result<AccountId, Failure> {
        // Asked first, since the email telling the old address is written from the website.
        let website = Website::addressed_to(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "Moving an account was asked from a website that is not the site's.",
            )
        })?;
        let reader = AccountId::from_str(&command.reader).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let at = command.stamp().requested_at();
        let judged = worth_of_moving_link(
            self.links.as_ref(),
            &self.accounts,
            &command.link,
            &reader,
            at,
        )
        .await?;
        let MovingLinkJudged::Works(works) = judged else {
            return Err(Box::new(Refused::new(
                "Link.NoLongerWorks",
                "The link cannot move the account.",
            )));
        };
        let (mut account, address) = *works;

        let from = account.email_address().as_str().to_owned();
        account
            .change_email_address(&address, &self.addresses.hash(&address), at)
            .map_err(as_refusal)?;
        if let Err(failure) = self.accounts.save(&mut account).await {
            let taken = failure
                .downcast_ref::<Refused>()
                .is_some_and(|refused| refused.code() == THE_ADDRESS_IS_TAKEN);
            if taken {
                return Err(Box::new(Refused::new(
                    "ChangeEmailAddress.Taken",
                    "The address has been given to another account since the move was asked for.",
                )));
            }
            return Err(failure);
        }

        self.queue
            .queue(EmailToQueue {
                kind: EMAIL_ADDRESS_CHANGED.to_owned(),
                to: from,
                account: Some(account.id().clone()),
                reply_to: None,
                language: command.language.clone(),
                website: website.host().to_owned(),
                fill: BTreeMap::from([("emailAddress".to_owned(), address.as_str().to_owned())]),
                link_works_until: None,
                queued_at: at,
            })
            .await?;
        Ok(account.id().clone())
    }
}
