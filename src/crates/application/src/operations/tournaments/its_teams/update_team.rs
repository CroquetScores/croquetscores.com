//! Correcting one of a tournament's teams: its name, its short name and the flag it flies, said
//! again together.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_teams::add_team::{TeamRequest, broken_by_team};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Correcting one of a tournament's teams.
#[derive(Debug)]
pub struct UpdateTeam {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// What the team is now.
    pub details: TeamRequest,
}

impl UpdateTeam {
    /// A correction of the team `team` to `details`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        details: TeamRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            details,
        }
    }
}

impl Command for UpdateTeam {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a team is updated to must carry, asked as a team to be added is, as the field `details`.
#[derive(Debug, Default)]
pub struct UpdateTeamValidator;

impl CommandValidator for UpdateTeamValidator {
    type Command = UpdateTeam;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_team` does, and it says why it does not.
    fn validate(&self, command: &UpdateTeam) -> Vec<BrokenRule> {
        broken_by_team(&command.details, "details")
    }
}

/// What correcting a team is done by.
pub struct UpdateTeamHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateTeamHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateTeamHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateTeamHandler<E> {
    /// Correcting the teams of the tournaments kept in `tournaments`, as the accounts kept in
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

/// The team corrected as the tournament allows it. Who may correct it, whether the tournament has
/// the team, what it asks of the name and short name, and calling the team's tests by its new
/// short name, are the tournament's.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateTeamHandler<E> {
    type Command = UpdateTeam;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::update_team` does, and it says why it does not.
    async fn handle(&self, command: &UpdateTeam) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdateTeam.NoSuchTournament",
        )
        .await?;
        let team = TeamId::from_str(&command.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        tournament
            .update_team(
                &team,
                &command.details.details(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
