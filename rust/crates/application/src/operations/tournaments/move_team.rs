//! Moving one of a tournament's teams up or down a place among those in use. Where it goes and what
//! order it is given are the tournament's to say.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournament_operations::{asked_by, tournament_for};

/// Moving one of a tournament's teams up or down a place.
#[derive(Debug)]
pub struct MoveTeam {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// Which way it is moved: `up` or `down`, and nothing else, as it was written.
    pub direction: String,
}

impl MoveTeam {
    /// A moving of the team `team` the way `direction`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        direction: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            direction: direction.into(),
        }
    }
}

impl Command for MoveTeam {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

// The way `written` says, where it says one: up or down, as written, and nothing else. Moving a
// team's player, moving a tournament's player, moving a competition, moving a competition's player,
// and moving a test's game read it the same.
pub(crate) fn direction_of(written: &str) -> Option<Direction> {
    match written {
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    }
}

/// Asked on the way in: that the way to move is up or down, as the field `direction`.
#[derive(Debug, Default)]
pub struct MoveTeamValidator;

impl CommandValidator for MoveTeamValidator {
    type Command = MoveTeam;

    fn validate(&self, command: &MoveTeam) -> Vec<BrokenRule> {
        if direction_of(&command.direction).is_some() {
            Vec::new()
        } else {
            vec![BrokenRule {
                code: "MoveTeam.NoSuchDirection",
                fields: vec!["direction".into()],
            }]
        }
    }
}

/// What moving a team is done by.
pub struct MoveTeamHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveTeamHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveTeamHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveTeamHandler<E> {
    /// Moving the teams of the tournaments kept in `tournaments`, as the accounts kept in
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

/// The team moved as the tournament allows it. Who may move it, whether the tournament has the
/// team, and whether the team or the tournament is archived, are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveTeamHandler<E> {
    type Command = MoveTeam;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::move_team` does, and it says why it does not.
    async fn handle(&self, command: &MoveTeam) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "MoveTeam.NoSuchTournament",
        )
        .await?;
        let team = TeamId::from_str(&command.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        // Up or down, and nothing else, once the validator has let it in; refused as it would have
        // been where nothing asked first.
        let direction = direction_of(&command.direction)
            .ok_or_else(|| Refused::new("MoveTeam.NoSuchDirection", "A team moves up or down."))?;
        tournament
            .move_team(&team, direction, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
