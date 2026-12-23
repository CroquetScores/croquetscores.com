//! Reversing the withdrawal of a competition's player, who will play on after all.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by,
};
use crate::ports::events::event_store::EventStore;

/// Reversing the withdrawal of a competition's player.
#[derive(Debug)]
pub struct ReverseWithdrawal {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The player, as their id in the competition is written.
    pub player: String,
}

impl ReverseWithdrawal {
    /// A reversing of the withdrawal of the competition's player `player`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
        }
    }
}

impl Command for ReverseWithdrawal {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What reversing a withdrawal is done by.
pub struct ReverseWithdrawalHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ReverseWithdrawalHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReverseWithdrawalHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ReverseWithdrawalHandler<E> {
    /// Reversing the withdrawals of the players of the competitions, kept in `competitions`, of the
    /// tournaments kept in `tournaments`, as the accounts kept in `accounts` ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
        }
    }
}

/// The withdrawal reversed, once the tournament has said the reader may. The player keeps the place
/// their withdrawal put them in, and whether a knockout can have them back is the competition's to
/// say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ReverseWithdrawalHandler<E> {
    type Command = ReverseWithdrawal;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Competition::reverse_withdrawal` or `competition_managed_by` does, and
    /// each says why it does not.
    async fn handle(&self, command: &ReverseWithdrawal) -> Result<(), Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "ReverseWithdrawal.NoSuchTournament",
        )
        .await?;
        let id = CompetitionPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a competition player's id.",
            )
        })?;
        managed
            .competition
            .reverse_withdrawal(
                &id,
                &managed.told,
                managed.by.account(),
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(())
    }
}
