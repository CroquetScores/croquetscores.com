//! Asking what a link to confirm an email address is worth, without following it: whether it would
//! confirm, whether it has expired, whether it no longer works, or whether its account is confirmed
//! already.
//!
//! Asked by the page the link opens, so that it knows whether to show the form or to say why there
//! is nothing to fill in. Nothing is recorded, and nothing about the account is answered but what a
//! reader holding the link is about to be told anyway.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::registering::confirmation_links::{
    ConfirmationLinkWorth, worth_of_confirmation_link,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

/// What `link` is worth, followed at `followed_at`.
///
/// It carries the moment it was followed, which a query does not usually, since nothing it does is
/// recorded; this one needs one all the same, because whether a link has expired is a comparison
/// against the moment somebody is asking. It is the moment the request arrived, as a command's is.
/// The confirmation sent from the page is judged again, the same way, at the moment it arrives, so
/// a link that worked when the page opened may have expired, or been used in another tab, by the
/// time the form is sent; the page has to show whatever confirming answers then.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct WhatAConfirmationLinkIsWorth {
    /// What the link carries.
    pub link: String,
    /// When it was followed.
    pub followed_at: ReadOnlyDate,
}

impl std::fmt::Debug for WhatAConfirmationLinkIsWorth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAConfirmationLinkIsWorth")
            .field("followed_at", &self.followed_at)
            .finish_non_exhaustive()
    }
}

impl Query for WhatAConfirmationLinkIsWorth {
    type Answer = ConfirmationLinkWorth;
}

/// What a confirmation link is worth, answered from the link and the account it names.
///
/// All of it is the judging confirming asks the same question of, so that the page a link opens
/// and the confirmation it sends judge a link the same way, and differ only where something
/// happened between the two. The account is loaded and put down again.
pub struct WhatAConfirmationLinkIsWorthHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for WhatAConfirmationLinkIsWorthHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAConfirmationLinkIsWorthHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> WhatAConfirmationLinkIsWorthHandler<E> {
    /// Asking, of `accounts`, about links read by `links`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>, links: Arc<dyn Links>) -> Self {
        Self { accounts, links }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for WhatAConfirmationLinkIsWorthHandler<E> {
    type Query = WhatAConfirmationLinkIsWorth;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `Links::read` does, as it says an implementation may.
    async fn handle(
        &self,
        query: &WhatAConfirmationLinkIsWorth,
    ) -> Result<ConfirmationLinkWorth, Failure> {
        Ok(worth_of_confirmation_link(
            self.links.as_ref(),
            &self.accounts,
            &query.link,
            query.followed_at,
        )
        .await?
        .worth())
    }
}
