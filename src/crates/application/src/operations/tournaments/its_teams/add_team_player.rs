//! Adding a player to one of a tournament's teams. It is answered with the new player's id.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// What a request says a team's player is, each as it was typed: their name, and the name the
/// world rankings know them by. With them, the world ranking player that name was chosen as, if
/// any, which is chosen rather than typed.
#[derive(Debug, Clone, Default)]
pub struct TeamPlayerRequest {
    /// What they are called.
    pub name: String,
    /// The name the world rankings know them by.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player their world ranking name was chosen as.
    pub world_ranking_player_id: Option<String>,
}

impl TeamPlayerRequest {
    /// The request as the tournament is lent it.
    #[must_use]
    pub fn details(&self) -> TeamPlayerDetails<'_> {
        TeamPlayerDetails {
            name: &self.name,
            world_ranking_name: self.world_ranking_name.as_deref(),
            world_ranking_player_id: self.world_ranking_player_id.as_deref(),
        }
    }
}

/// Adding a player to one of a tournament's teams.
#[derive(Debug)]
pub struct AddTeamPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// What the player is.
    pub player: TeamPlayerRequest,
}

impl AddTeamPlayer {
    /// An adding of `player` to the team `team`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        player: TeamPlayerRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            player,
        }
    }
}

impl Command for AddTeamPlayer {
    type Answer = TeamPlayerId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The rule `player` breaks of a team player's own, as the field `field`, or nothing where it
/// breaks none: asked as making the player asks it, before the tournament says where they come.
/// Adding a player names the field `player`, and correcting one names it `details`.
#[must_use]
pub fn broken_by_team_player(player: &TeamPlayerRequest, field: &'static str) -> Vec<BrokenRule> {
    match TeamPlayer::ensure_valid(&player.details()) {
        Ok(()) => Vec::new(),
        Err(broken) => vec![BrokenRule {
            code: broken.code(),
            fields: vec![field.into()],
        }],
    }
}

/// What a player to be added to a team must carry, asked on the way in: a person's name, and not
/// a bye's, and a world ranking name that is one if there is one.
#[derive(Debug, Default)]
pub struct AddTeamPlayerValidator;

impl CommandValidator for AddTeamPlayerValidator {
    type Command = AddTeamPlayer;

    fn validate(&self, command: &AddTeamPlayer) -> Vec<BrokenRule> {
        broken_by_team_player(&command.player, "player")
    }
}

/// What adding a player to a team is done by.
pub struct AddTeamPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddTeamPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddTeamPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddTeamPlayerHandler<E> {
    /// Adding players to the teams of the tournaments kept in `tournaments`, as the accounts kept
    /// in `accounts` ask.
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

/// The player added to the team under a new id, which is the answer. Whether the account may add
/// one, whether the tournament has the team, and what the team asks of its players, are the
/// tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddTeamPlayerHandler<E> {
    type Command = AddTeamPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_team_player` does, and it says why it does not.
    async fn handle(&self, command: &AddTeamPlayer) -> Result<TeamPlayerId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddTeamPlayer.NoSuchTournament",
        )
        .await?;
        let team = TeamId::from_str(&command.team).map_err(|failure| {
            Refused::new(failure.code(), "The team asked about is not a team's id.")
        })?;
        let id = TeamPlayerId::mint();
        tournament
            .add_team_player(
                &team,
                &id,
                &command.player.details(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
