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
use croquetscores_domain::refused::Refused;

use crate::aggregate_repository::AggregateRepository;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::operations::accounts::role_operations::administrator_asking;
use crate::operations::world_rankings::importing_world_ranking_players::{
    Asked, ImportParts, Report, import_world_ranking_players,
};
use crate::world_ranking_lists::WorldRankingSport;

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

impl ImportWorldRankingPlayers {
    /// Importing, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing`, as every command is.
    pub fn new(
        account: impl Into<String>,
        report: Report,
        requested_at: Option<ReadOnlyDate>,
        website: impl Into<String>,
    ) -> Result<Self, Refused> {
        Ok(Self {
            stamp: Stamp::new(requested_at, None)?,
            account: account.into(),
            report,
            website: website.into(),
        })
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
