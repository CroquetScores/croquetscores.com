//! Correcting a player in one of a tournament's teams: their name and their world ranking name,
//! said again together.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_teams::add_team_player::{
    TeamPlayerRequest, broken_by_team_player,
};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Correcting a player in one of a tournament's teams.
#[derive(Debug)]
pub struct UpdateTeamPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// The player, as their id is written.
    pub player: String,
    /// What the player is now.
    pub details: TeamPlayerRequest,
}

impl UpdateTeamPlayer {
    /// A correction of the player `player` of the team `team` to `details`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        player: impl Into<String>,
        details: TeamPlayerRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            player: player.into(),
            details,
        }
    }
}

impl Command for UpdateTeamPlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a player's correction must carry, asked on the way in: what a player added must.
#[derive(Debug, Default)]
pub struct UpdateTeamPlayerValidator;

impl CommandValidator for UpdateTeamPlayerValidator {
    type Command = UpdateTeamPlayer;

    fn validate(&self, command: &UpdateTeamPlayer) -> Vec<BrokenRule> {
        broken_by_team_player(&command.details, "details")
    }
}

/// What correcting a team's player is done by.
pub struct UpdateTeamPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateTeamPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateTeamPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateTeamPlayerHandler<E> {
    /// Correcting the players of the teams of the tournaments kept in `tournaments`, as the
    /// accounts kept in `accounts` ask.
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

/// The player corrected. Whether the account may correct them, whether the tournament has the
/// team and the team the player, and what the team asks of its players' names, are the
/// tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateTeamPlayerHandler<E> {
    type Command = UpdateTeamPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::update_team_player` does, and it says why it does not.
    async fn handle(&self, command: &UpdateTeamPlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdateTeamPlayer.NoSuchTournament",
        )
        .await?;
        let team = TeamId::from_str(&command.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        let player = TeamPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a team player's id.",
            )
        })?;
        tournament
            .update_team_player(
                &team,
                &player,
                &command.details.details(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
