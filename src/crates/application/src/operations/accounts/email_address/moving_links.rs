//! What a link to confirm moving an account to another address is worth, to the reader who followed
//! it, asked once and answered the same way wherever it is asked: by the page the link opens before
//! it shows the button, and by moving before it moves anything.

use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// How long a link to confirm moving works, in hours: as long as one to confirm an address.
pub const MOVING_LINK_WORKS_FOR_HOURS: i64 = 24;

/// What a link to confirm moving was judged to be worth.
#[derive(Debug)]
pub enum MovingLinkJudged {
    /// It would move the account to the address. Boxed, since the answer that is not it carries
    /// nothing.
    Works(Box<(Account, EmailAddress)>),
    /// It would move nothing, whatever the reason: there is nothing to be had for any of them.
    NoLongerWorks,
}

/// What `link` is worth at `at` to the reader signed in to `reader`.
///
/// One refusal for every way it can be worth nothing, as forgetting's links have. A link works only
/// for the account it was sent for, and only for a reader signed in to it; and only for an asking
/// the account still has waiting, which a move made since spends, so that a link works once and no
/// older one works after it.
///
/// # Errors
///
/// The store's failure.
///
/// # Panics
///
/// Where `Links::read` does, as it says an implementation may.
pub async fn worth_of_moving_link<E: EventStore<Event = Event>>(
    links: &dyn Links,
    accounts: &AggregateRepository<AccountState, E>,
    link: &str,
    reader: &AccountId,
    at: ReadOnlyDate,
) -> Result<MovingLinkJudged, Failure> {
    let Some(carried) = links.read(link) else {
        return Ok(MovingLinkJudged::NoLongerWorks);
    };
    let Some(reference) = carried.reference.as_deref() else {
        return Ok(MovingLinkJudged::NoLongerWorks);
    };
    if carried.purpose != LinkPurpose::ChangeEmailAddress
        || carried.account != *reader
        || carried.works_until < at
    {
        return Ok(MovingLinkJudged::NoLongerWorks);
    }
    let Some(account) = accounts.load(&carried.account).await? else {
        return Ok(MovingLinkJudged::NoLongerWorks);
    };
    // A forgotten account has no move waiting, since forgetting spends every one asked for, so its
    // links find nothing here without its being asked whether it is forgotten.
    let Some(address) = account.move_asked_for(reference).cloned() else {
        return Ok(MovingLinkJudged::NoLongerWorks);
    };
    Ok(MovingLinkJudged::Works(Box::new((account, address))))
}
