//! Changing a player in one of a tournament's teams' world ranking name, and nothing else about
//! them, as a tournament player's is changed: what a world ranking officer may do to any team player
//! of their sport, and a manager to their tournament's.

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
use croquetscores_domain::tournaments::value_objects::world_ranking_name::WorldRankingName;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Changing a team player's world ranking name alone.
#[derive(Debug)]
pub struct ChangeTeamPlayerWorldRankingName {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The team, as its id is written.
    pub team: String,
    /// The player, as their id is written.
    pub player: String,
    /// The name the world rankings are to know them by, as it was typed; blank for their own.
    pub world_ranking_name: String,
    /// The site's id for the world ranking player it was chosen as, where it was chosen as one.
    pub world_ranking_player_id: Option<String>,
}

impl ChangeTeamPlayerWorldRankingName {
    /// A changing of the world ranking name of the player `player` of the team `team` to
    /// `world_ranking_name`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        team: impl Into<String>,
        player: impl Into<String>,
        world_ranking_name: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            team: team.into(),
            player: player.into(),
            world_ranking_name: world_ranking_name.into(),
            world_ranking_player_id: None,
        }
    }

    /// The same change, tied to the world ranking player `world_ranking_player_id`, or to nobody
    /// where it is nothing.
    #[must_use]
    pub fn tied_to(self, world_ranking_player_id: Option<String>) -> Self {
        Self {
            world_ranking_player_id,
            ..self
        }
    }
}

impl Command for ChangeTeamPlayerWorldRankingName {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a team player's world ranking name changed to must be, asked on the way in: one, or blank.
#[derive(Debug, Default)]
pub struct ChangeTeamPlayerWorldRankingNameValidator;

impl CommandValidator for ChangeTeamPlayerWorldRankingNameValidator {
    type Command = ChangeTeamPlayerWorldRankingName;

    fn validate(&self, command: &ChangeTeamPlayerWorldRankingName) -> Vec<BrokenRule> {
        match WorldRankingName::new(&command.world_ranking_name) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["worldRankingName".into()],
            }],
        }
    }
}

/// What changing a team player's world ranking name is done by.
pub struct ChangeTeamPlayerWorldRankingNameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeTeamPlayerWorldRankingNameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeTeamPlayerWorldRankingNameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeTeamPlayerWorldRankingNameHandler<E> {
    /// Changing team players' world ranking names in the tournaments kept in `tournaments`, as the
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

/// The world ranking name changed as the tournament allows it. Who may change it, whether the
/// sport has world rankings, whether the tournament has the team and the team the player, and
/// whether any of them is archived are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeTeamPlayerWorldRankingNameHandler<E> {
    type Command = ChangeTeamPlayerWorldRankingName;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::change_team_player_world_ranking_name` does, and it says
    /// why it does not.
    async fn handle(&self, command: &ChangeTeamPlayerWorldRankingName) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ChangeTeamPlayerWorldRankingName.NoSuchTournament",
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
            .change_team_player_world_ranking_name(
                &team,
                &player,
                &command.world_ranking_name,
                command.world_ranking_player_id.as_deref(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
