//! What a key an app sends may do in one tournament, asked before the app writes to it, so that it
//! can tell the reader they are not a manager or a scorer before they send a score and not after a
//! write is refused. A reader signed in to the website, whose app is known by their session and
//! sends no key, asks the same of their own account (#1643).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::api_keys::identify_api_key::{
    IdentifyApiKey, IdentifyApiKeyHandler,
};
use crate::operations::tournaments::itself::tournaments_of_account::{
    PartInTournament, TournamentsByAccount,
};

/// What `key` may do in the tournament `tournament`. Its `Debug` leaves the key out,
/// since it is a way in.
pub struct WhatAKeyMayDoInTournament {
    /// The key, as the app sent it.
    pub key: String,
    /// The tournament, as its id is written.
    pub tournament: String,
}

impl std::fmt::Debug for WhatAKeyMayDoInTournament {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAKeyMayDoInTournament")
            .field("tournament", &self.tournament)
            .finish_non_exhaustive()
    }
}

/// What a key may do in a tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhatAKeyMayDo {
    /// The part the key's account has in the tournament.
    pub part: PartInTournament,
    /// Whether the key may read the tournament.
    pub may_read: bool,
    /// Whether the key may write to the tournament.
    pub may_write: bool,
}

impl Query for WhatAKeyMayDoInTournament {
    type Answer = Option<WhatAKeyMayDo>;
}

/// What asking what a key may do in a tournament is done by.
pub struct WhatAKeyMayDoInTournamentHandler {
    identifying: IdentifyApiKeyHandler,
    parts: Arc<dyn TournamentsByAccount>,
}

impl std::fmt::Debug for WhatAKeyMayDoInTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAKeyMayDoInTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl WhatAKeyMayDoInTournamentHandler {
    /// Knowing the key as `identifying` does, and the part its account has as `parts` keeps it.
    #[must_use]
    pub fn new(identifying: IdentifyApiKeyHandler, parts: Arc<dyn TournamentsByAccount>) -> Self {
        Self { identifying, parts }
    }
}

/// The part is asked of the read model and never of the tournament's events, since an app asks on
/// every request it makes (#699). A key that does not work is answered with nothing, and the
/// tournament is asked about only once the key is known, so that a key that does not work tells
/// nobody which tournaments there are. A key limited to another tournament may do nothing in this
/// one, and a key writes only where it was made able to, its account manages or scores the
/// tournament, and the tournament is not archived.
#[async_trait]
impl QueryHandler for WhatAKeyMayDoInTournamentHandler {
    type Query = WhatAKeyMayDoInTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `QueryHandler::handle` does, as it says an implementation may.
    async fn handle(
        &self,
        query: &WhatAKeyMayDoInTournament,
    ) -> Result<Option<WhatAKeyMayDo>, Failure> {
        let Some(identified) = self
            .identifying
            .handle(&IdentifyApiKey {
                key: query.key.clone(),
            })
            .await?
        else {
            return Ok(None);
        };
        // The account is the one the key was made by, as the read model of keys holds it: one that
        // is no account's id is something having gone wrong there, with no code to answer it with.
        let account = AccountId::from_str(&identified.account).map_err(as_refusal)?;
        let found = self
            .parts
            .part_in(&query.tournament, &account)
            .await?
            .ok_or_else(|| {
                Box::new(Refused::new(
                    "WhatAKeyMayDoInTournament.NoSuchTournament",
                    "There is no such tournament.",
                )) as Failure
            })?;
        let in_its_tournament = identified
            .tournament
            .as_ref()
            .is_none_or(|limited_to| *limited_to == query.tournament);
        Ok(Some(WhatAKeyMayDo {
            part: found.part,
            may_read: identified.may_read && in_its_tournament,
            may_write: identified.may_write
                && in_its_tournament
                && found.part != PartInTournament::Neither
                && !found.archived,
        }))
    }
}

/// What the reader signed in to `account` may do in the tournament `tournament`, for an app that is
/// known by the reader's session and sends no key.
#[derive(Debug)]
pub struct WhatAReaderMayDoInTournament {
    /// The account the reader is signed in to.
    pub account: AccountId,
    /// The tournament, as its id is written.
    pub tournament: String,
}

impl Query for WhatAReaderMayDoInTournament {
    // The same answer a key is given, so that an app reads either alike.
    type Answer = WhatAKeyMayDo;
}

/// What asking what a reader signed in may do in a tournament is done by.
pub struct WhatAReaderMayDoInTournamentHandler {
    parts: Arc<dyn TournamentsByAccount>,
}

impl std::fmt::Debug for WhatAReaderMayDoInTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WhatAReaderMayDoInTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl WhatAReaderMayDoInTournamentHandler {
    /// Knowing the part the reader's account has as `parts` keeps it.
    #[must_use]
    pub fn new(parts: Arc<dyn TournamentsByAccount>) -> Self {
        Self { parts }
    }
}

/// Asked of the read model, as a key's part is and for the same reason. A reader may read whatever
/// the tournament, as anybody may, and writes where a key with no limits of its own would: where
/// their account manages or scores the tournament and it is not archived.
#[async_trait]
impl QueryHandler for WhatAReaderMayDoInTournamentHandler {
    type Query = WhatAReaderMayDoInTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Where `QueryHandler::handle` does, as it says an implementation may.
    async fn handle(&self, query: &WhatAReaderMayDoInTournament) -> Result<WhatAKeyMayDo, Failure> {
        let found = self
            .parts
            .part_in(&query.tournament, &query.account)
            .await?
            .ok_or_else(|| {
                Box::new(Refused::new(
                    "WhatAReaderMayDoInTournament.NoSuchTournament",
                    "There is no such tournament.",
                )) as Failure
            })?;
        Ok(WhatAKeyMayDo {
            part: found.part,
            may_read: true,
            may_write: found.part != PartInTournament::Neither && !found.archived,
        })
    }
}
