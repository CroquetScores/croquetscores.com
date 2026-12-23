//! Restoring the archived score of a game in one of a tournament's competitions.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_or_scored_by, game_written,
    keep_losers_knockouts_in_step,
};
use crate::ports::events::event_store::EventStore;

/// Restoring an archived score, so that it counts again, in the place it was added in.
#[derive(Debug)]
pub struct RestoreGame {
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

impl RestoreGame {
    /// A restoring of the game `game` of the competition `competition`, asked for at
    /// `requested_at`.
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

impl Command for RestoreGame {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What restoring a game is done by.
pub struct RestoreGameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RestoreGameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RestoreGameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RestoreGameHandler<E> {
    /// Restoring the games of the competitions, kept in `competitions`, of the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask.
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

/// The game restored, by a manager or a scorer, whoever entered or archived it, since a score is
/// the tournament's and not the scorer's. Whether it can be, as one that could be added now, is
/// the competition's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RestoreGameHandler<E> {
    type Command = RestoreGame;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Where
    /// `keep_losers_knockouts_in_step` does, as it says. Otherwise never in practice: only where
    /// `Competition::restore_game` or `competition_managed_or_scored_by` does, and each says why it
    /// does not.
    async fn handle(&self, command: &RestoreGame) -> Result<(), Failure> {
        let mut managed = competition_managed_or_scored_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "RestoreGame.NoSuchTournament",
        )
        .await?;
        let id = game_written(&command.game)?;
        let at = command.stamp().requested_at();
        managed
            .competition
            .restore_game(&id, &managed.told, managed.by.account(), at)
            .map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        // A game brought back decides its match again, so the knockouts that take the losers of its
        // rounds may have its loser again.
        keep_losers_knockouts_in_step(
            &self.competitions,
            &managed.tournament,
            &managed.id,
            managed.by.account(),
            at,
            Some(&Competition::from(root)),
        )
        .await?;
        Ok(())
    }
}
