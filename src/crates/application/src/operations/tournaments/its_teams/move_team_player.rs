//! Moving a player in one of a tournament's teams up or down a place among the team's players in
//! use. Where they go and what order they are given are the tournament's to say.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Moving a player in one of a tournament's teams up or down a place.
#[derive(Debug)]
pub struct MoveTeamPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// The player, as their id is written.
    pub player: String,
    /// Which way it is moved: `up` or `down`, and nothing else, as it was written.
    pub direction: String,
}

impl MoveTeamPlayer {
    /// A moving of the player `player` of the team `team` the way `direction`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        player: impl Into<String>,
        direction: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            player: player.into(),
            direction: direction.into(),
        }
    }
}

impl Command for MoveTeamPlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up or down, as the field `direction`.
#[derive(Debug, Default)]
pub struct MoveTeamPlayerValidator;

impl CommandValidator for MoveTeamPlayerValidator {
    type Command = MoveTeamPlayer;

    fn validate(&self, command: &MoveTeamPlayer) -> Vec<BrokenRule> {
        if command.direction.parse::<Direction>().is_ok() {
            Vec::new()
        } else {
            vec![BrokenRule {
                code: "MoveTeamPlayer.NoSuchDirection",
                fields: vec!["direction".into()],
            }]
        }
    }
}

/// What moving a team's player is done by.
pub struct MoveTeamPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveTeamPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveTeamPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveTeamPlayerHandler<E> {
    /// Moving the players of the teams of the tournaments kept in `tournaments`, as the accounts
    /// kept in `accounts` ask.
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

/// The player moved as the tournament allows it. Who may move them, whether the tournament has the
/// team and the team the player, and whether the player, the team or the tournament is archived,
/// are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveTeamPlayerHandler<E> {
    type Command = MoveTeamPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::move_team_player` does, and it says why it does not.
    async fn handle(&self, command: &MoveTeamPlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "MoveTeamPlayer.NoSuchTournament",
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
        // Up or down, and nothing else, once the validator has let it in; refused as it would have
        // been where nothing asked first.
        let direction = command.direction.parse::<Direction>().map_err(|_| {
            Refused::new(
                "MoveTeamPlayer.NoSuchDirection",
                "A player moves up or down.",
            )
        })?;
        tournament
            .move_team_player(
                &team,
                &player,
                direction,
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
