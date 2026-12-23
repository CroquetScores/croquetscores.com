//! Reversing the withdrawal of a game's score, so that it counts again in its block or Swiss.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionState;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_or_scored_by, game_written,
};
use crate::ports::events::event_store::EventStore;

/// Reversing the withdrawal of a game's score, so that it counts again.
#[derive(Debug)]
pub struct ReverseGameWithdrawal {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The game, as its id is written.
    pub game: String,
}

impl ReverseGameWithdrawal {
    /// A reversing of the withdrawal of the game `game` of the competition `competition`, asked for
    /// at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        game: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            game: game.into(),
        }
    }
}

impl Command for ReverseGameWithdrawal {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What reversing the withdrawal of a game is done by.
pub struct ReverseGameWithdrawalHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ReverseGameWithdrawalHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReverseGameWithdrawalHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ReverseGameWithdrawalHandler<E> {
    /// Reversing the withdrawal of the games of the competitions, kept in `competitions`, of the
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

/// The game's withdrawal reversed, by a manager or a scorer, whoever withdrew it, since a score is
/// the tournament's and not the scorer's. Whether it can be is the competition's to say. Only a
/// block's or a Swiss's game is withdrawn, and a losers knockout takes only a knockout's losers, so
/// there are none to keep in step, unlike when a game is archived or restored.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ReverseGameWithdrawalHandler<E> {
    type Command = ReverseGameWithdrawal;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Competition::reverse_game_withdrawal` or
    /// `competition_managed_or_scored_by` does, and each says why it does not.
    async fn handle(&self, command: &ReverseGameWithdrawal) -> Result<(), Failure> {
        let mut managed = competition_managed_or_scored_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "ReverseGameWithdrawal.NoSuchTournament",
        )
        .await?;
        let id = game_written(&command.game)?;
        let at = command.stamp().requested_at();
        managed
            .competition
            .reverse_game_withdrawal(&id, &managed.told, managed.by.account(), at)
            .map_err(as_refusal)?;
        self.competitions
            .save(&mut AggregateRoot::from(managed.competition))
            .await?;
        Ok(())
    }
}
