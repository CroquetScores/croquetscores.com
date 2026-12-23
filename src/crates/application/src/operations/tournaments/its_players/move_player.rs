//! Moving one of a tournament's players up or down a place among those not archived. Where they go
//! and what order they are given are the tournament's to say. A competition's player is moved by
//! `MoveCompetitionPlayer`.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::orders::{Direction, Moving};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Moving one of a tournament's players up or down a place.
#[derive(Debug)]
pub struct MovePlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The player, as their id is written.
    pub player: String,
    /// Which way they are moved: `up`, `down` or `to` a place, and nothing else, as it was
    /// written.
    pub direction: String,
    /// The place they moved to, the first being 1, counted among those in use. Read only
    /// where the way is `to`: up and down need none, and a place sent with them says nothing of
    /// where they go.
    pub place: Option<i64>,
}

impl MovePlayer {
    /// A moving of the player `player` the way `direction`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        player: impl Into<String>,
        direction: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            player: player.into(),
            direction: direction.into(),
            place: None,
        }
    }
}

impl MovePlayer {
    /// The same moving, to the place `place`, which a move `to` a place reads.
    #[must_use]
    pub fn to_place(self, place: Option<i64>) -> Self {
        Self { place, ..self }
    }
}

// The way `command` says, or the code of the rule it breaks: a way that is none of up, down and
// to, or to with no place said.
fn way_of(command: &MovePlayer) -> Result<Moving, &'static str> {
    if command.direction == "to" {
        return command
            .place
            .map(Moving::To)
            .ok_or("MovePlayer.NoSuchPlace");
    }
    command
        .direction
        .parse::<Direction>()
        .map(Moving::Way)
        .map_err(|_| "MovePlayer.NoSuchDirection")
}

impl Command for MovePlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up, down or to a place, as the field `direction`.
#[derive(Debug, Default)]
pub struct MovePlayerValidator;

impl CommandValidator for MovePlayerValidator {
    type Command = MovePlayer;

    fn validate(&self, command: &MovePlayer) -> Vec<BrokenRule> {
        match way_of(command) {
            Ok(_) => Vec::new(),
            Err(code) => vec![BrokenRule {
                code,
                fields: vec![if code == "MovePlayer.NoSuchPlace" {
                    "place".into()
                } else {
                    "direction".into()
                }],
            }],
        }
    }
}

/// What moving a tournament's player is done by.
pub struct MovePlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MovePlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MovePlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MovePlayerHandler<E> {
    /// Moving the players of the tournaments kept in `tournaments`, as the accounts kept in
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

/// The player moved as the tournament allows it. Who may move them, whether the tournament has the
/// player, and whether the player or the tournament is archived, are the tournament's to refuse.
/// The competitions they are in keep them where they are, since each one's order is its own.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MovePlayerHandler<E> {
    type Command = MovePlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::move_player` or `Tournament::place_player` does, and each
    /// says why it does not.
    async fn handle(&self, command: &MovePlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "MovePlayer.NoSuchTournament",
        )
        .await?;
        let player = TournamentPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a tournament player's id.",
            )
        })?;
        // Up, down or to a place said, and nothing else, once the validator has let it in;
        // refused as it would have been where nothing asked first.
        let way = way_of(command)
            .map_err(|code| Refused::new(code, "A player moves up, down, or to the place said."))?;
        let at = command.stamp().requested_at();
        match way {
            Moving::Way(direction) => tournament.move_player(&player, direction, &by, at),
            Moving::To(place) => tournament.place_player(&player, place, &by, at),
        }
        .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
