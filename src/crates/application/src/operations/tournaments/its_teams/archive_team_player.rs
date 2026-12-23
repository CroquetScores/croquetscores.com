//! Archiving a player in one of a tournament's teams, unless they have played.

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
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// Archiving a player in one of a tournament's teams.
#[derive(Debug)]
pub struct ArchiveTeamPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// The player, as their id is written.
    pub player: String,
}

impl ArchiveTeamPlayer {
    /// An archiving of the player `player` of the team `team`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        player: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            player: player.into(),
        }
    }
}

impl Command for ArchiveTeamPlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What archiving a team's player is done by.
pub struct ArchiveTeamPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ArchiveTeamPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArchiveTeamPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ArchiveTeamPlayerHandler<E> {
    /// Archiving the players of the teams of the tournaments kept in `tournaments`, as the
    /// accounts kept in `accounts` ask, with whether a player has played asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            games,
        }
    }
}

/// The player archived. Whether they have played is the games' to say, since the tournament does
/// not keep its tests' games; whether the account may archive them, whether the tournament has the
/// team and the team the player, and the refusal of a player who has played, are the tournament's.
///
/// The games are asked before the tournament refuses anything, since only the tournament knows
/// what it would refuse and in what order.
///
/// Nothing ties what the games said to what is saved: a game recorded in a test while this request
/// is underway is appended to the test, not the tournament, so neither request is refused, and the
/// player is archived with a game in use. Closing it would take the request's transaction
/// serializable, or a lock both requests take, which is a change to every command and not to this
/// one.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ArchiveTeamPlayerHandler<E> {
    type Command = ArchiveTeamPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::archive_team_player` does, and it says why it does not.
    async fn handle(&self, command: &ArchiveTeamPlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ArchiveTeamPlayer.NoSuchTournament",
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
        let has_played = self
            .games
            .team_player_has_played(tournament.id(), &player)
            .await?;
        tournament
            .archive_team_player(
                &team,
                &player,
                has_played,
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
