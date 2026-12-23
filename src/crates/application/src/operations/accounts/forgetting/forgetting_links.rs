//! What a link to confirm forgetting an account is worth, to the reader who followed it, asked once
//! and answered the same way wherever it is asked.

use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// How long a link to confirm forgetting works, in minutes: short, because what it does cannot be
/// undone, and one that sat in an inbox for days would be a way to forget the account for whoever
/// came across it.
pub const FORGETTING_LINK_WORKS_FOR_MINUTES: i64 = 15;

/// What a link to confirm forgetting was judged to be worth.
#[derive(Debug)]
pub enum ForgettingLinkJudged {
    /// It would forget the account. Boxed, since the answers that are not it carry nothing.
    Works(Box<Account>),
    /// It would forget nothing, whatever the reason: there is nothing to be had for any of them.
    NoLongerWorks,
    /// It names the site's last administrator, who is not to be forgotten.
    LastAdministrator,
}

/// What `link` is worth at `at` to the reader signed in to `reader`, the administrators being
/// `administrators`.
///
/// It works only for the account it was sent for, and only for a reader signed in to it; and only
/// once, since a forgotten account is forgotten. The last administrator is told apart, so that the
/// page can say why, which tells nobody anything about anybody else.
///
/// # Errors
///
/// The store's failure.
///
/// # Panics
///
/// Where `Links::read` does, as it says an implementation may.
pub async fn worth_of_forgetting_link<E: EventStore<Event = Event>>(
    links: &dyn Links,
    accounts: &AggregateRepository<AccountState, E>,
    link: &str,
    reader: &AccountId,
    at: ReadOnlyDate,
    administrators: &[AccountId],
) -> Result<ForgettingLinkJudged, Failure> {
    let Some(carried) = links.read(link) else {
        return Ok(ForgettingLinkJudged::NoLongerWorks);
    };
    if carried.purpose != LinkPurpose::ConfirmForgetting
        || carried.account != *reader
        || carried.works_until < at
    {
        return Ok(ForgettingLinkJudged::NoLongerWorks);
    }
    let Some(account) = accounts
        .load(&carried.account)
        .await?
        .filter(|account| !account.forgotten())
    else {
        return Ok(ForgettingLinkJudged::NoLongerWorks);
    };
    if account.is_administrator()
        && administrators
            .iter()
            .all(|administrator| administrator == account.id())
    {
        return Ok(ForgettingLinkJudged::LastAdministrator);
    }
    Ok(ForgettingLinkJudged::Works(Box::new(account)))
}
