//! Importing the players the world rankings know, both sports' lists, as an administrator asks for
//! it (`import_world_ranking_players.feature`).
//!
//! It runs its own transactions: reading a list takes as long as the rankings' site takes, and a
//! transaction held open across that would hold a connection doing nothing.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::world_rankings::importing_world_ranking_players::{
    Asked, ImportParts, Report, import_world_ranking_players,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// Importing the players, as the account `account` asks.
pub struct ImportWorldRankingPlayers {
    stamp: Stamp,
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
    /// Told each thing the import says, as it says it, so that whoever asked can pass it on while
    /// the rest is still being read.
    pub report: Report,
    /// The host of the website it was asked on.
    pub website: String,
}

// Written out without `report`, which is a function and has nothing to say of itself.
impl std::fmt::Debug for ImportWorldRankingPlayers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImportWorldRankingPlayers")
            .field("stamp", &self.stamp)
            .field("account", &self.account)
            .field("website", &self.website)
            .finish_non_exhaustive()
    }
}

impl ImportWorldRankingPlayers {
    /// Importing, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        report: Report,
        requested_at: ReadOnlyDate,
        website: impl Into<String>,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            report,
            website: website.into(),
        }
    }
}

impl Command for ImportWorldRankingPlayers {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    fn runs_its_own_transactions(&self) -> bool {
        true
    }
}

/// What importing is done by.
pub struct ImportWorldRankingPlayersHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    parts: ImportParts,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ImportWorldRankingPlayersHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImportWorldRankingPlayersHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ImportWorldRankingPlayersHandler<E> {
    /// Importing, done with `parts`, for the administrators among `accounts`.
    #[must_use]
    pub fn new(accounts: Arc<AggregateRepository<AccountState, E>>, parts: ImportParts) -> Self {
        Self { accounts, parts }
    }
}

/// Whoever asks is found to be an administrator in a read-only transaction that is finished with
/// before any list is read. The lists are then read and kept as the refresh of one sport's names
/// keeps them (`importing_world_ranking_players`).
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ImportWorldRankingPlayersHandler<E> {
    type Command = ImportWorldRankingPlayers;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue`, `WorldRankingLists::association_croquet_players`,
    /// `WorldRankingLists::golf_croquet_players`, `WorldRankingPlayers::keep_association_croquet`,
    /// `WorldRankingPlayers::keep_golf_croquet` or `RenamesFollowed::follow` does, as each says an
    /// implementation may.
    async fn handle(&self, command: &ImportWorldRankingPlayers) -> Result<(), Failure> {
        self.parts
            .transactions
            .in_read_only_transaction(Box::pin(async {
                administrator_asking(&self.accounts, &command.account).await?;
                Ok(())
            }))
            .await?;
        // An administrator who imports is told of a list refused for its names every time, since
        // they are the one importing.
        let asked = Asked {
            website: &command.website,
            emails_administrator: true,
        };
        import_world_ranking_players(
            &self.parts,
            asked,
            command.report.as_ref(),
            command.stamp().requested_at(),
            &WorldRankingSport::BOTH,
        )
        .await
    }
}
