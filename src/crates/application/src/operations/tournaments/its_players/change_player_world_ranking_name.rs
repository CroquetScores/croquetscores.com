//! Changing one of a tournament's players' world ranking name, and nothing else about them: what a
//! world ranking officer may do to any player of their sport, and a manager to their tournament's.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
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

/// Changing a tournament player's world ranking name alone.
#[derive(Debug)]
pub struct ChangePlayerWorldRankingName {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The player, as their id is written.
    pub player: String,
    /// The name the world rankings are to know them by, as it was typed; blank for their own.
    pub world_ranking_name: String,
    /// The site's id for the world ranking player it was chosen as, where it was chosen as one.
    pub world_ranking_player_id: Option<String>,
}

impl ChangePlayerWorldRankingName {
    /// A changing of `player`'s world ranking name to `world_ranking_name`, asked for at
    /// `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        player: impl Into<String>,
        world_ranking_name: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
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

impl Command for ChangePlayerWorldRankingName {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a world ranking name changed to must be, asked on the way in: one, or blank.
#[derive(Debug, Default)]
pub struct ChangePlayerWorldRankingNameValidator;

impl CommandValidator for ChangePlayerWorldRankingNameValidator {
    type Command = ChangePlayerWorldRankingName;

    fn validate(&self, command: &ChangePlayerWorldRankingName) -> Vec<BrokenRule> {
        match WorldRankingName::new(&command.world_ranking_name) {
            Ok(_) => Vec::new(),
            Err(broken) => vec![BrokenRule {
                code: broken.code().as_str(),
                fields: vec!["worldRankingName".into()],
            }],
        }
    }
}

/// What changing a player's world ranking name is done by.
pub struct ChangePlayerWorldRankingNameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangePlayerWorldRankingNameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangePlayerWorldRankingNameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangePlayerWorldRankingNameHandler<E> {
    /// Changing world ranking names in the tournaments kept in `tournaments`, as the accounts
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

/// The world ranking name changed as the tournament allows it. Who may change it, whether the
/// sport has world rankings and whether the tournament has the player are the tournament's to
/// refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangePlayerWorldRankingNameHandler<E> {
    type Command = ChangePlayerWorldRankingName;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::change_world_ranking_name` does, and it says why it does
    /// not.
    async fn handle(&self, command: &ChangePlayerWorldRankingName) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ChangePlayerWorldRankingName.NoSuchTournament",
        )
        .await?;
        let player = TournamentPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a tournament player's id.",
            )
        })?;
        tournament
            .change_world_ranking_name(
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
