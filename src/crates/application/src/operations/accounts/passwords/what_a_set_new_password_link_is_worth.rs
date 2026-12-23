//! Asking what a link to set a new password is worth, without using it: whether it would set one,
//! whether it has expired, or whether it no longer works.
//!
//! Asked by the page the link opens, so that a reader whose link has expired or been used is told
//! so on arrival rather than after choosing a password that was never going to be kept. Nothing is
//! recorded, and nothing is claimed: asking must not be what spends the link.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::passwords::set_new_password_links::{
    SetNewPasswordLinkWorth, worth_of_set_new_password_link,
};
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

/// What `link` is worth, followed at `followed_at`, which it carries for the reason asking what a
/// confirmation link is worth does: whether a link has expired is a comparison against the moment
/// somebody is asking about.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct WhatASetNewPasswordLinkIsWorth {
    /// What the link carries.
    pub link: String,
    /// When it was followed.
    pub followed_at: ReadOnlyDate,
}

impl std::fmt::Debug for WhatASetNewPasswordLinkIsWorth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatASetNewPasswordLinkIsWorth")
            .field("followed_at", &self.followed_at)
            .finish_non_exhaustive()
    }
}

impl Query for WhatASetNewPasswordLinkIsWorth {
    type Answer = SetNewPasswordLinkWorth;
}

/// What a link to set a new password is worth, answered from the link, the account it names, and
/// whether a setting has already spent it.
///
/// All of it is the judging setting a new password asks the same question of, so that the page a
/// link opens and the setting it sends judge a link the same way. The account is loaded and put
/// down again, and the record of requests carried out is only read.
pub struct WhatASetNewPasswordLinkIsWorthHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
    handled: Arc<dyn HandledRequests>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for WhatASetNewPasswordLinkIsWorthHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatASetNewPasswordLinkIsWorthHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> WhatASetNewPasswordLinkIsWorthHandler<E> {
    /// Asking, of `accounts`, about links read by `links` and spent as `handled` has written down.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        links: Arc<dyn Links>,
        handled: Arc<dyn HandledRequests>,
    ) -> Self {
        Self {
            accounts,
            links,
            handled,
        }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for WhatASetNewPasswordLinkIsWorthHandler<E> {
    type Query = WhatASetNewPasswordLinkIsWorth;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `Links::read` does, as it says an implementation may.
    async fn handle(
        &self,
        query: &WhatASetNewPasswordLinkIsWorth,
    ) -> Result<SetNewPasswordLinkWorth, Failure> {
        Ok(worth_of_set_new_password_link(
            self.links.as_ref(),
            &self.accounts,
            self.handled.as_ref(),
            &query.link,
            query.followed_at,
        )
        .await?
        .worth())
    }
}
