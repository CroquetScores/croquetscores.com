//! Correcting one of a tournament's players: everything they are, said again.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_players::add_player::{PlayerRequest, broken_by_player};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Correcting one of a tournament's players.
#[derive(Debug)]
pub struct UpdatePlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The player, as their id is written.
    pub player: String,
    /// What the player is now.
    pub details: PlayerRequest,
}

impl UpdatePlayer {
    /// A correction of the player `player` to `details`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        player: impl Into<String>,
        details: PlayerRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            player: player.into(),
            details,
        }
    }
}

impl Command for UpdatePlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a player's correction must carry, asked on the way in as adding a player asks it, and
/// named as the field `player`, so that a page shows it where it shows an adding's.
#[derive(Debug, Default)]
pub struct UpdatePlayerValidator;

impl CommandValidator for UpdatePlayerValidator {
    type Command = UpdatePlayer;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_player` does, and it says why it does not.
    fn validate(&self, command: &UpdatePlayer) -> Vec<BrokenRule> {
        broken_by_player(&command.details)
    }
}

/// What correcting a tournament's player is done by.
pub struct UpdatePlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdatePlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdatePlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdatePlayerHandler<E> {
    /// Correcting the players of the tournaments kept in `tournaments`, as the accounts kept in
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

/// The player corrected. Whether the account may correct them, whether the tournament has them,
/// whether either is archived, and whether another player has the name, are the tournament's and
/// the player's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdatePlayerHandler<E> {
    type Command = UpdatePlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::update_player` does, and it says why it does not.
    async fn handle(&self, command: &UpdatePlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdatePlayer.NoSuchTournament",
        )
        .await?;
        let player = TournamentPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a tournament player's id.",
            )
        })?;
        tournament
            .update_player(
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
