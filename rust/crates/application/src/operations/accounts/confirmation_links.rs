//! What a link to confirm an email address is worth, asked once and answered the same way wherever
//! it is asked.
//!
//! Two things ask it. Confirming asks before it changes anything, because a link that no longer
//! works leaves nothing to have typed into. The page the link opens asks before it shows the form,
//! because a reader whose link has expired is owed that on arrival rather than after filling in a
//! name and a password that were never going to be kept. They are the same question, so the order
//! the answers come in is written down once here rather than twice.
//!
//! That order is the substance of it. A link is only ever called expired once it is known to be one
//! of ours, unaltered, and for an account that could still be confirmed, because an expired link is
//! not the end of it: it still shows which account it was sent for and can be traded for a new one,
//! and offering that trade for an account that is forgotten, or already confirmed, would be offering
//! something that cannot be had.

use croquetscores_domain::accounts::account::{Account, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::links::{LinkPurpose, Links};

/// How long a link to confirm an address works, in hours. Confirming says why. Said here, where the
/// link is judged.
pub const CONFIRMATION_LINK_WORKS_FOR_HOURS: i64 = 24;

/// What a confirmation link is worth: one that would confirm, with the account it names, so that
/// whoever asked does not load it a second time to use it; or one of the codes confirming is
/// refused with, since the page that shows the answer shows the same page for each however it came
/// by it.
#[derive(Debug)]
pub enum ConfirmationLinkWorth {
    /// It would confirm the account it names. Boxed, since the answers that are not it carry
    /// nothing, and an answer is handed back far more often than it is kept.
    Works(Box<Account>),
    /// It has stopped working, and a new one can be asked for.
    Expired,
    /// It was not made here, was made for something else, or names an account that cannot be
    /// confirmed.
    NoLongerWorks,
    /// The account it names is confirmed already.
    AlreadyConfirmed,
}

impl ConfirmationLinkWorth {
    /// The code of the answer.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Works(_) => "Link.Works",
            Self::Expired => "Link.Expired",
            Self::NoLongerWorks => "Link.NoLongerWorks",
            Self::AlreadyConfirmed => "Account.AlreadyConfirmed",
        }
    }
}

/// What `link` is worth at `at`, to whoever followed it.
///
/// Reading the link comes first, because what it is worth needs the account it names and there is
/// no account to read until the link has been read. A link the site made for something else,
/// setting a new password or forgetting an account, is worth nothing here rather than followed:
/// what it is for is signed with the rest exactly so that one cannot stand in for another.
///
/// # Errors
///
/// The store's own failure reading the account.
pub async fn worth_of_confirmation_link<E: EventStore<Event = Event>>(
    links: &dyn Links,
    accounts: &AggregateRepository<AccountState, E>,
    link: &str,
    at: ReadOnlyDate,
) -> Result<ConfirmationLinkWorth, Failure> {
    let Some(carried) = links.read(link) else {
        return Ok(ConfirmationLinkWorth::NoLongerWorks);
    };
    if carried.purpose != LinkPurpose::ConfirmEmailAddress {
        return Ok(ConfirmationLinkWorth::NoLongerWorks);
    }

    // An account the link names and the store has never heard of is a link nobody here made for
    // anything that exists.
    let Some(account) = accounts.load(&carried.account).await? else {
        return Ok(ConfirmationLinkWorth::NoLongerWorks);
    };
    if account.forgotten() {
        return Ok(ConfirmationLinkWorth::NoLongerWorks);
    }

    // Asked here rather than of the account, because the account says nothing about it: confirming
    // a confirmed account records nothing and refuses nothing. Without this a second submission
    // would be answered as though it had confirmed the address, under a name and a password thrown
    // away.
    if account.confirmed() {
        return Ok(ConfirmationLinkWorth::AlreadyConfirmed);
    }

    if carried.works_until < at {
        return Ok(ConfirmationLinkWorth::Expired);
    }

    Ok(ConfirmationLinkWorth::Works(Box::new(account)))
}
