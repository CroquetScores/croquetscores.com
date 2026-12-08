//! Archiving one of a tournament's teams. Whether it plays in a test in use is the tournament's own
//! to know, since its tests are its competitions.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournament_operations::{asked_by, tournament_for};

/// Archiving one of a tournament's teams.
#[derive(Debug)]
pub struct ArchiveTeam {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
}

impl ArchiveTeam {
    /// An archiving of the team `team`, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing`, as every command is.
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        requested_at: Option<ReadOnlyDate>,
    ) -> Result<Self, Refused> {
        Ok(Self {
            stamp: Stamp::new(requested_at, None)?,
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
        })
    }
}

impl Command for ArchiveTeam {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What archiving a team is done by.
pub struct ArchiveTeamHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> ArchiveTeamHandler<E> {
    /// Archiving the teams of the tournaments kept in `tournaments`, as the accounts kept in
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

/// The team archived as the tournament allows it. Who may archive it, whether the tournament has
/// the team, and whether it is in a test in use, are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ArchiveTeamHandler<E> {
    type Command = ArchiveTeam;

    async fn handle(&self, command: &ArchiveTeam) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ArchiveTeam.NoSuchTournament",
        )
        .await?;
        let team = TeamId::read(&command.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        tournament
            .archive_team(&team, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
