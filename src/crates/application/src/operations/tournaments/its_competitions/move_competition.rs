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
use croquetscores_domain::tournaments::orders::{Direction, Moving};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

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
    /// Which way it is moved: `up`, `down` or `to` a place, and nothing else, as it was
    /// written.
    pub direction: String,
    /// The place it moved to, the first being 1, counted among those in use. Read only
    /// where the way is `to`: up and down need none, and a place sent with them says nothing of
    /// where it goes.
    pub place: Option<i64>,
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
            place: None,
        }
    }
}

impl MoveCompetition {
    /// The same moving, to the place `place`, which a move `to` a place reads.
    #[must_use]
    pub fn to_place(self, place: Option<i64>) -> Self {
        Self { place, ..self }
    }
}

// The way `command` says, or the code of the rule it breaks: a way that is none of up, down and
// to, or to with no place said.
fn way_of(command: &MoveCompetition) -> Result<Moving, &'static str> {
    if command.direction == "to" {
        return command
            .place
            .map(Moving::To)
            .ok_or("MoveCompetition.NoSuchPlace");
    }
    command
        .direction
        .parse::<Direction>()
        .map(Moving::Way)
        .map_err(|_| "MoveCompetition.NoSuchDirection")
}

impl Command for MoveCompetition {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up, down or to a place, as the field `direction`,
/// read as moving a team reads it.
#[derive(Debug, Default)]
pub struct MoveCompetitionValidator;

impl CommandValidator for MoveCompetitionValidator {
    type Command = MoveCompetition;

    fn validate(&self, command: &MoveCompetition) -> Vec<BrokenRule> {
        match way_of(command) {
            Ok(_) => Vec::new(),
            Err(code) => vec![BrokenRule {
                code,
                fields: vec![if code == "MoveCompetition.NoSuchPlace" {
                    "place".into()
                } else {
                    "direction".into()
                }],
            }],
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
    /// practice: only where `Tournament::move_competition` or `Tournament::place_competition` does,
    /// and each says why it does not.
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
        // Up, down or to a place said, and nothing else, once the validator has let it in;
        // refused as it would have been where nothing asked first.
        let way = way_of(command).map_err(|code| {
            Refused::new(code, "A competition moves up, down, or to the place said.")
        })?;
        let at = command.stamp().requested_at();
        match way {
            Moving::Way(direction) => tournament.move_competition(&id, direction, &by, at),
            Moving::To(place) => tournament.place_competition(&id, place, &by, at),
        }
        .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
