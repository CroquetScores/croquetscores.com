//! Asking what a link to confirm forgetting an account is worth to the reader signed in, without
//! forgetting anything: whether the page the link opens shows the button that forgets the account,
//! says the link no longer works, or tells the site's last administrator what would let them be
//! forgotten.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::forgetting::forgetting_links::{
    ForgettingLinkJudged, worth_of_forgetting_link,
};
use crate::operations::accounts::roles::role_operations::AccountsByRole;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

/// What `link` is worth to the reader signed in to `reader`, followed at `followed_at`, which it
/// carries for the reason asking what a confirmation link is worth does: whether it still works is
/// a comparison against the moment somebody is asking.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct WhatAForgettingLinkIsWorth {
    /// What the link carries.
    pub link: String,
    /// The account the reader is signed in to, as its id is written.
    pub reader: String,
    /// When it was followed.
    pub followed_at: ReadOnlyDate,
}

impl std::fmt::Debug for WhatAForgettingLinkIsWorth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAForgettingLinkIsWorth")
            .field("reader", &self.reader)
            .field("followed_at", &self.followed_at)
            .finish_non_exhaustive()
    }
}

/// What a link to confirm forgetting is worth. Every way it is worth nothing is the one answer,
/// since a new link is asked for from the account rather than traded for an old one; the last
/// administrator is told apart, since what stands in their way is the role, which they can give to
/// somebody else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgettingLinkWorth {
    /// It would forget the account.
    Works,
    /// It would forget nothing.
    NoLongerWorks,
    /// It names the site's last administrator, who is not to be forgotten.
    LastAdministrator,
}

impl ForgettingLinkWorth {
    /// The code of the answer, which is the code forgetting is refused with where it is refused.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Works => "Link.Works",
            Self::NoLongerWorks => "Link.NoLongerWorks",
            Self::LastAdministrator => "ForgetAccount.LastAdministrator",
        }
    }
}

impl Query for WhatAForgettingLinkIsWorth {
    type Answer = ForgettingLinkWorth;
}

/// What a link to confirm forgetting is worth, asked as forgetting asks it. The account is loaded
/// and put down again.
///
/// The administrators are read without being held, unlike forgetting's, since nothing is decided
/// here that another request could undo: forgetting asks again, holding them.
pub struct WhatAForgettingLinkIsWorthHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
    by_role: Arc<dyn AccountsByRole>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for WhatAForgettingLinkIsWorthHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAForgettingLinkIsWorthHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> WhatAForgettingLinkIsWorthHandler<E> {
    /// Asking, of `accounts`, about links read by `links`, the administrators found in `by_role`.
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

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for WhatAForgettingLinkIsWorthHandler<E> {
    type Query = WhatAForgettingLinkIsWorth;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `Links::read` does, as it says an implementation may.
    async fn handle(
        &self,
        query: &WhatAForgettingLinkIsWorth,
    ) -> Result<ForgettingLinkWorth, Failure> {
        let reader = AccountId::from_str(&query.reader).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let administrators = self.by_role.holding(Role::Administrator).await?;
        let judged = worth_of_forgetting_link(
            self.links.as_ref(),
            &self.accounts,
            &query.link,
            &reader,
            query.followed_at,
            &administrators,
        )
        .await?;
        Ok(match judged {
            ForgettingLinkJudged::Works(_) => ForgettingLinkWorth::Works,
            ForgettingLinkJudged::NoLongerWorks => ForgettingLinkWorth::NoLongerWorks,
            ForgettingLinkJudged::LastAdministrator => ForgettingLinkWorth::LastAdministrator,
        })
    }
}
