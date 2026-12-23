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

use std::fmt;

use croquetscores_domain::accounts::account::{Account, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// How long a link to confirm an address works, in hours. Confirming says why. Said here, where the
/// link is judged.
pub const CONFIRMATION_LINK_WORKS_FOR_HOURS: i64 = 24;

/// The kind of email that sends a link to confirm an address again: what registering sends an
/// address registered and not yet confirmed, and what asking for the link again sends. One kind,
/// so that the two are the one email, written the one way and counted as one.
pub const CONFIRM_ADDRESS_AGAIN: &str = "Email.ConfirmAddressAgain";

/// What a confirmation link is worth. Named by the codes confirming is refused with, and one more
/// for a link that would confirm, because the page that shows the answer shows the same page for
/// each however it came by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationLinkWorth {
    /// It would confirm the account it names.
    Works,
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
    pub fn code(self) -> &'static str {
        match self {
            Self::Works => "Link.Works",
            Self::Expired => "Link.Expired",
            Self::NoLongerWorks => "Link.NoLongerWorks",
            Self::AlreadyConfirmed => "Account.AlreadyConfirmed",
        }
    }
}

/// Why a link would not confirm: every worth but working, so that a link judged not to work cannot
/// be said to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationLinkRefusal {
    /// It has stopped working, and a new one can be asked for.
    Expired,
    /// It was not made here, was made for something else, or names an account that cannot be
    /// confirmed.
    NoLongerWorks,
    /// The account it names is confirmed already.
    AlreadyConfirmed,
}

impl ConfirmationLinkRefusal {
    /// The code a confirming is refused with for it.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.worth().code()
    }

    /// What a link refused for this is worth.
    #[must_use]
    pub fn worth(self) -> ConfirmationLinkWorth {
        match self {
            Self::Expired => ConfirmationLinkWorth::Expired,
            Self::NoLongerWorks => ConfirmationLinkWorth::NoLongerWorks,
            Self::AlreadyConfirmed => ConfirmationLinkWorth::AlreadyConfirmed,
        }
    }
}

impl fmt::Display for ConfirmationLinkRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ConfirmationLinkRefusal {}

/// What a link was judged to be worth, and the account it names where that account is one a
/// confirmation could still be kept against, so that whoever asked does not load it a second time
/// to use it.
#[derive(Debug)]
pub enum ConfirmationLinkJudged {
    /// It would confirm the account it names. Boxed, since the answers that are not it carry
    /// nothing.
    Works(Box<Account>),
    /// It would not, for the reason given.
    WorksNot(ConfirmationLinkRefusal),
}

impl ConfirmationLinkJudged {
    /// What the link is worth.
    #[must_use]
    pub fn worth(&self) -> ConfirmationLinkWorth {
        match self {
            Self::Works(_) => ConfirmationLinkWorth::Works,
            Self::WorksNot(refusal) => refusal.worth(),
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
///
/// # Panics
///
/// Where `Links::read` does, as it says an implementation may.
pub async fn worth_of_confirmation_link<E: EventStore<Event = Event>>(
    links: &dyn Links,
    accounts: &AggregateRepository<AccountState, E>,
    link: &str,
    at: ReadOnlyDate,
) -> Result<ConfirmationLinkJudged, Failure> {
    let Some(carried) = links.read(link) else {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::NoLongerWorks,
        ));
    };
    if carried.purpose != LinkPurpose::ConfirmEmailAddress {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::NoLongerWorks,
        ));
    }

    // An account the link names and the store has never heard of is a link nobody here made for
    // anything that exists.
    let Some(account) = accounts.load(&carried.account).await? else {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::NoLongerWorks,
        ));
    };
    if account.forgotten() {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::NoLongerWorks,
        ));
    }

    // Asked here rather than of the account, because the account says nothing about it: confirming
    // a confirmed account records nothing and refuses nothing. Without this a second submission
    // would be answered as though it had confirmed the address, under a name and a password thrown
    // away.
    if account.confirmed() {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::AlreadyConfirmed,
        ));
    }

    if carried.works_until < at {
        return Ok(ConfirmationLinkJudged::WorksNot(
            ConfirmationLinkRefusal::Expired,
        ));
    }

    Ok(ConfirmationLinkJudged::Works(Box::new(account)))
}
