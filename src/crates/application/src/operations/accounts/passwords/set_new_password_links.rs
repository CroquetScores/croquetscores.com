//! What a link to set a new password is worth, asked once and answered the same way wherever it is
//! asked: what asking to set a password and asking for a way back in send, and what setting a new
//! password follows.

use std::fmt;

use croquetscores_domain::accounts::account::{Account, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::moments::AN_HOUR;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// How long a link to set a new password works, in hours. An hour, where confirming's work for a
/// day, because whoever holds one can take the account, which whoever holds a link to confirm an
/// address cannot. Said here, where it is judged, because when a link was made is worked out from
/// it: the link carries when it stops working and nothing else.
pub const SET_NEW_PASSWORD_LINK_HOURS: i64 = 1;

/// What the link is written down as once a setting has spent it: the part the site signed, and
/// nothing around it. The page that shows the form and the submission it sends carry the same link
/// in different addresses, and both must name one link. Written, since the two share the requests
/// already carried out.
#[must_use]
pub fn spent(link: &str) -> String {
    let signed = link
        .split_once('?')
        .and_then(|(_, query)| query.split('&').find_map(|pair| pair.strip_prefix("link=")))
        .unwrap_or(link);
    format!("set-new-password:{signed}")
}

/// What a link to set a new password is worth. Named by the codes setting one is refused with for
/// its link, and one more for a link that would set one, because the page that shows the answer
/// shows the same page for each however it came by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetNewPasswordLinkWorth {
    /// It would set a password on the account it names.
    Works,
    /// It has stopped working, and a new one can be asked for.
    Expired,
    /// It was not made here, was made for something else, has been spent, or names an account
    /// that cannot be given a password.
    NoLongerWorks,
}

impl SetNewPasswordLinkWorth {
    /// The code of the answer.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Works => "Link.Works",
            Self::Expired => "Link.Expired",
            Self::NoLongerWorks => "Link.NoLongerWorks",
        }
    }
}

/// Why a link to set a new password would not set one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetNewPasswordLinkRefusal {
    /// It has stopped working, and a new one can be asked for.
    Expired,
    /// It was not made here, was made for something else, has been spent, or names an account
    /// that cannot be given a password.
    NoLongerWorks,
}

impl SetNewPasswordLinkRefusal {
    /// The code a setting is refused with for it.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.worth().code()
    }

    /// What a link refused for this is worth.
    #[must_use]
    pub fn worth(self) -> SetNewPasswordLinkWorth {
        match self {
            Self::Expired => SetNewPasswordLinkWorth::Expired,
            Self::NoLongerWorks => SetNewPasswordLinkWorth::NoLongerWorks,
        }
    }
}

impl fmt::Display for SetNewPasswordLinkRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for SetNewPasswordLinkRefusal {}

/// What a link to set a new password was judged to be worth: the account it would set one on, or
/// why it would not.
#[derive(Debug)]
pub enum SetNewPasswordLinkJudged {
    /// It would set a password on the account it names. Boxed, since the answers that are not it
    /// carry nothing.
    Works(Box<Account>),
    /// It would not, for the reason given.
    WorksNot(SetNewPasswordLinkRefusal),
}

impl SetNewPasswordLinkJudged {
    /// What the link is worth.
    #[must_use]
    pub fn worth(&self) -> SetNewPasswordLinkWorth {
        match self {
            Self::Works(_) => SetNewPasswordLinkWorth::Works,
            Self::WorksNot(refusal) => refusal.worth(),
        }
    }
}

/// What `link` is worth at `at`.
///
/// A link that has been used is worth nothing rather than expired, because there is nothing to be
/// had for it: whether it has been used is asked of what writes down the requests already carried
/// out, which is where a setting that was kept wrote it. So is one made before the password was
/// last set, and one made before the account last moved to another address.
///
/// # Errors
///
/// The store's own failure, or the record of requests'.
///
/// # Panics
///
/// Where `Links::read` does, as it says an implementation may.
pub async fn worth_of_set_new_password_link<E: EventStore<Event = Event>>(
    links: &dyn Links,
    accounts: &AggregateRepository<AccountState, E>,
    handled: &dyn HandledRequests,
    link: &str,
    at: ReadOnlyDate,
) -> Result<SetNewPasswordLinkJudged, Failure> {
    let no_longer_works = Ok(SetNewPasswordLinkJudged::WorksNot(
        SetNewPasswordLinkRefusal::NoLongerWorks,
    ));
    let Some(carried) = links.read(link) else {
        return no_longer_works;
    };
    // A link the site made for something else, confirming an address or forgetting an account,
    // is worth nothing here rather than followed: what it is for is signed with the rest exactly
    // so that one cannot stand in for another.
    if carried.purpose != LinkPurpose::SetNewPassword {
        return no_longer_works;
    }
    let Some(account) = accounts.load(&carried.account).await? else {
        return no_longer_works;
    };
    if account.forgotten() {
        return no_longer_works;
    }
    // An account nobody has confirmed has no password to replace, and giving it one here would
    // hand it to whoever asked.
    if !account.confirmed() {
        return no_longer_works;
    }
    if handled.was_handled(&spent(link), at).await? {
        return no_longer_works;
    }
    // Spent, too, by a password set with any other link after it was made: a reader who has used
    // one has chosen their password, and the others still in their inbox would each be a way to
    // change it again. Strictly after, because an account can be confirmed in the moment a link is
    // asked for, and that link has not been spent by anything.
    let made_at = carried.works_until.to_millis() - SET_NEW_PASSWORD_LINK_HOURS * AN_HOUR;
    if account
        .password_set_at()
        .is_some_and(|set_at| made_at < set_at.to_millis())
    {
        return no_longer_works;
    }
    // And by the account moving to another address after it was made: the link went to the
    // address it moved from, which a reader may have moved away from because it is no longer
    // theirs. Strictly after, for the same reason.
    if account
        .moved_at()
        .is_some_and(|moved_at| made_at < moved_at.to_millis())
    {
        return no_longer_works;
    }
    if carried.works_until < at {
        return Ok(SetNewPasswordLinkJudged::WorksNot(
            SetNewPasswordLinkRefusal::Expired,
        ));
    }
    Ok(SetNewPasswordLinkJudged::Works(Box::new(account)))
}
