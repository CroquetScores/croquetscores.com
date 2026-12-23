//! Asking what a link to confirm moving is worth to the reader signed in, without moving anything:
//! so that the page the link opens can say where the account will move to before anybody presses
//! anything.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::email_address::moving_links::{
    MovingLinkJudged, worth_of_moving_link,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::links::Links;

/// What `link` is worth to the reader signed in to `reader`, followed at `followed_at`, which it
/// carries for the reason asking what a confirmation link is worth does: whether it still works is
/// a comparison against the moment somebody is asking.
///
/// Its `Debug` leaves the link out, since it is a way in.
pub struct WhatAMovingLinkIsWorth {
    /// What the link carries.
    pub link: String,
    /// The account the reader is signed in to, as its id is written.
    pub reader: String,
    /// When it was followed.
    pub followed_at: ReadOnlyDate,
}

impl std::fmt::Debug for WhatAMovingLinkIsWorth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAMovingLinkIsWorth")
            .field("reader", &self.reader)
            .field("followed_at", &self.followed_at)
            .finish_non_exhaustive()
    }
}

/// What a link to confirm moving is worth, and where it moves the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MovingLinkWorth {
    /// It moves the account to the address.
    Works(String),
    /// It moves nothing.
    NoLongerWorks,
}

impl Query for WhatAMovingLinkIsWorth {
    type Answer = MovingLinkWorth;
}

/// What a link to confirm moving is worth, asked as moving asks it. The account is loaded and put
/// down again.
pub struct WhatAMovingLinkIsWorthHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for WhatAMovingLinkIsWorthHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAMovingLinkIsWorthHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> WhatAMovingLinkIsWorthHandler<E> {
    /// Asking, of `accounts`, about links read by `links`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>, links: Arc<dyn Links>) -> Self {
        Self { accounts, links }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for WhatAMovingLinkIsWorthHandler<E> {
    type Query = WhatAMovingLinkIsWorth;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `Links::read` does, as it says an implementation may.
    async fn handle(&self, query: &WhatAMovingLinkIsWorth) -> Result<MovingLinkWorth, Failure> {
        let reader = AccountId::from_str(&query.reader).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        let judged = worth_of_moving_link(
            self.links.as_ref(),
            &self.accounts,
            &query.link,
            &reader,
            query.followed_at,
        )
        .await?;
        Ok(match judged {
            MovingLinkJudged::Works(works) => MovingLinkWorth::Works(works.1.as_str().to_owned()),
            MovingLinkJudged::NoLongerWorks => MovingLinkWorth::NoLongerWorks,
        })
    }
}
