//! Adding a team to a tournament played by teams. It is answered with the new team's id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamId};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// What a request says a team is, each as it was typed: its name, its short name, and the flag it
/// flies, if any.
#[derive(Debug, Clone, Default)]
pub struct TeamRequest {
    /// What it is called.
    pub name: String,
    /// What its tests are called by.
    pub short_name: String,
    /// The name of the flag it flies.
    pub flag: Option<String>,
}

impl TeamRequest {
    /// The request as the tournament is lent it.
    #[must_use]
    pub fn details(&self) -> TeamDetails<'_> {
        TeamDetails {
            name: &self.name,
            short_name: &self.short_name,
            flag: self.flag.as_deref(),
        }
    }
}

/// Adding a team to a tournament.
#[derive(Debug)]
pub struct AddTeam {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the team is.
    pub team: TeamRequest,
}

impl AddTeam {
    /// An adding of `team`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: TeamRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team,
        }
    }
}

impl Command for AddTeam {
    type Answer = TeamId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The rule `team` breaks of a team's own, as the field `field`, or nothing where it breaks none:
/// asked as making the team asks it, before the tournament says where it comes.
///
/// # Panics
///
/// Never in practice: only where `Team::ensure_valid` does, and it says why it does not.
#[must_use]
pub fn broken_by_team(team: &TeamRequest, field: &'static str) -> Vec<BrokenRule> {
    match Team::ensure_valid(&team.details()) {
        Ok(()) => Vec::new(),
        Err(broken) => vec![BrokenRule {
            code: broken.code(),
            fields: vec![field.into()],
        }],
    }
}

/// What a team to be added must carry, asked on the way in: a team name, a short name no longer
/// than it, and a flag there is if there is one.
#[derive(Debug, Default)]
pub struct AddTeamValidator;

impl CommandValidator for AddTeamValidator {
    type Command = AddTeam;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_team` does, and it says why it does not.
    fn validate(&self, command: &AddTeam) -> Vec<BrokenRule> {
        broken_by_team(&command.team, "team")
    }
}

/// What adding a team is done by.
pub struct AddTeamHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddTeamHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddTeamHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddTeamHandler<E> {
    /// Adding teams to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
    /// ask.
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

/// The team added to the tournament under a new id, which is the answer. Whether the account may
/// add one, and what the tournament asks of its teams, are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddTeamHandler<E> {
    type Command = AddTeam;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_team` does, and it says why it does not.
    async fn handle(&self, command: &AddTeam) -> Result<TeamId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddTeam.NoSuchTournament",
        )
        .await?;
        let id = TeamId::mint();
        tournament
            .add_team(
                &id,
                &command.team.details(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
