//! Moving one of a test's scores up or down a place, to list the test's scores as they were played.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionState;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_or_scored_by, game_written,
};
use crate::ports::events::event_store::EventStore;

/// Moving one of a test's scores up or down a place.
#[derive(Debug)]
pub struct MoveGame {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The test, as its id is written.
    pub competition: String,
    /// The game, as its id is written.
    pub game: String,
    /// Which way it is moved: `up` or `down`, and nothing else, as it was written.
    pub direction: String,
}

impl MoveGame {
    /// A moving of the game `game` of the test `competition` the way `direction`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        game: impl Into<String>,
        direction: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            game: game.into(),
            direction: direction.into(),
        }
    }
}

impl Command for MoveGame {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up or down, as the field `direction`, read as
/// moving a team reads it.
#[derive(Debug, Default)]
pub struct MoveGameValidator;

impl CommandValidator for MoveGameValidator {
    type Command = MoveGame;

    fn validate(&self, command: &MoveGame) -> Vec<BrokenRule> {
        if command.direction.parse::<Direction>().is_ok() {
            Vec::new()
        } else {
            vec![BrokenRule {
                code: "MoveGame.NoSuchDirection",
                fields: vec!["direction".into()],
            }]
        }
    }
}

/// What moving a test's game is done by.
pub struct MoveGameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveGameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveGameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveGameHandler<E> {
    /// Moving the games of the tests, kept in `competitions`, of the tournaments kept in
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

/// The game moved, by a manager or a scorer, since listing the scores as they were played is part
/// of entering them. Whether it can be, and where it goes, are the competition's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveGameHandler<E> {
    type Command = MoveGame;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Competition::move_game` or `competition_managed_or_scored_by` does,
    /// and each says why it does not.
    async fn handle(&self, command: &MoveGame) -> Result<(), Failure> {
        let mut managed = competition_managed_or_scored_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "MoveGame.NoSuchTournament",
        )
        .await?;
        let id = game_written(&command.game)?;
        // Up or down, and nothing else, once the validator has let it in; refused as it would have
        // been where nothing asked first.
        let direction = command.direction.parse::<Direction>().map_err(|_| {
            Refused::new(
                "MoveGame.NoSuchDirection",
                "A test's score moves up or down.",
            )
        })?;
        let at = command.stamp().requested_at();
        managed
            .competition
            .move_game(&id, direction, &managed.told, managed.by.account(), at)
            .map_err(as_refusal)?;
        self.competitions
            .save(&mut AggregateRoot::from(managed.competition))
            .await?;
        Ok(())
    }
}
