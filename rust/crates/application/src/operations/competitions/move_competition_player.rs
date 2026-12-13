//! Moving one of a competition's players up or down a place among those who have not withdrawn.
//! Called so, rather than moving a player, so that it is not taken for moving a tournament's
//! player, which puts the player in the tournament's order and not in a competition's.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    CompetitionError, CompetitionPlayerId, CompetitionState,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by,
};

/// Moving one of a competition's players up or down a place.
#[derive(Debug)]
pub struct MoveCompetitionPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The player, as their id in the competition is written.
    pub player: String,
    /// Which way they are moved: `up` or `down`, and nothing else, as it was written.
    pub direction: String,
    /// Where the player is a bye, its order in the competition, since every bye has the same id.
    pub bye_order: Option<i64>,
}

impl MoveCompetitionPlayer {
    /// A moving of the competition's player `player`, or of the bye with the order `bye_order`,
    /// the way `direction`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        direction: impl Into<String>,
        bye_order: Option<i64>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
            direction: direction.into(),
            bye_order,
        }
    }
}

impl Command for MoveCompetitionPlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up or down, as the field `direction`, read as
/// moving a team reads it.
#[derive(Debug, Default)]
pub struct MoveCompetitionPlayerValidator;

impl CommandValidator for MoveCompetitionPlayerValidator {
    type Command = MoveCompetitionPlayer;

    fn validate(&self, command: &MoveCompetitionPlayer) -> Vec<BrokenRule> {
        if command.direction.parse::<Direction>().is_ok() {
            Vec::new()
        } else {
            vec![BrokenRule {
                code: "MoveCompetitionPlayer.NoSuchDirection",
                fields: vec!["direction".into()],
            }]
        }
    }
}

/// What moving a competition's player is done by.
pub struct MoveCompetitionPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveCompetitionPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveCompetitionPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveCompetitionPlayerHandler<E> {
    /// Moving the players of the competitions, kept in `competitions`, of the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
        }
    }
}

/// The player moved, once the tournament has said the reader may. Where they go and what order
/// they are given are the competition's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveCompetitionPlayerHandler<E> {
    type Command = MoveCompetitionPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `CompetitionPlayerId::bye`, `Competition::move_bye`,
    /// `Competition::move_player` or `competition_managed_by` does, and each says why it does not.
    async fn handle(&self, command: &MoveCompetitionPlayer) -> Result<(), Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "MoveCompetitionPlayer.NoSuchTournament",
        )
        .await?;
        let id = CompetitionPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a competition player's id.",
            )
        })?;
        // Up or down, and nothing else, once the validator has let it in; refused as it would have
        // been where nothing asked first.
        let direction = command.direction.parse::<Direction>().map_err(|_| {
            Refused::new(
                "MoveCompetitionPlayer.NoSuchDirection",
                "A competition's player moves up or down.",
            )
        })?;
        let at = command.stamp().requested_at();
        let moved = if id == CompetitionPlayerId::bye() {
            // A bye with no order said is one the competition does not have.
            let Some(order) = command.bye_order else {
                return Err(as_refusal(CompetitionError::NoSuchPlayer).into());
            };
            managed
                .competition
                .move_bye(order, direction, &managed.told, managed.by.account(), at)
        } else {
            // A player is named by their own id, which no one else has, so a bye's order sent
            // with it says nothing of them and is not asked about, as the TypeScript did not.
            managed
                .competition
                .move_player(&id, direction, &managed.told, managed.by.account(), at)
        };
        moved.map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(())
    }
}
