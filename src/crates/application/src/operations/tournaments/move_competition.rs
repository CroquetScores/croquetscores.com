//! Moving one of a tournament's competitions up or down a place among those not archived, of
//! whatever kind. Where it goes and what order it is given are the tournament's to say.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournament_operations::{asked_by, tournament_for};

/// Moving one of a tournament's competitions up or down a place.
#[derive(Debug)]
pub struct MoveCompetition {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// Which way it is moved: `up` or `down`, and nothing else, as it was written.
    pub direction: String,
}

impl MoveCompetition {
    /// A moving of the competition `competition` the way `direction`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        direction: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            direction: direction.into(),
        }
    }
}

impl Command for MoveCompetition {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up or down, as the field `direction`, read as
/// moving a team reads it.
#[derive(Debug, Default)]
pub struct MoveCompetitionValidator;

impl CommandValidator for MoveCompetitionValidator {
    type Command = MoveCompetition;

    fn validate(&self, command: &MoveCompetition) -> Vec<BrokenRule> {
        if command.direction.parse::<Direction>().is_ok() {
            Vec::new()
        } else {
            vec![BrokenRule {
                code: "MoveCompetition.NoSuchDirection",
                fields: vec!["direction".into()],
            }]
        }
    }
}

/// What moving a competition is done by.
pub struct MoveCompetitionHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveCompetitionHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveCompetitionHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveCompetitionHandler<E> {
    /// Moving the competitions of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
        }
    }
}

/// The competition moved as the tournament allows it. Who may move it, whether the tournament has
/// the competition, and whether the competition or the tournament is archived, are the
/// tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveCompetitionHandler<E> {
    type Command = MoveCompetition;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::move_competition` does, and it says why it does not.
    async fn handle(&self, command: &MoveCompetition) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "MoveCompetition.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        // Up or down, and nothing else, once the validator has let it in; refused as it would have
        // been where nothing asked first.
        let direction = command.direction.parse::<Direction>().map_err(|_| {
            Refused::new(
                "MoveCompetition.NoSuchDirection",
                "A competition moves up or down.",
            )
        })?;
        tournament
            .move_competition(&id, direction, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
