//! Removing a player entered in one of a tournament's competitions by mistake. A player removed is
//! gone, and can be entered again.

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
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by,
};
use crate::ports::events::event_store::EventStore;

/// Removing a competition's player.
#[derive(Debug)]
pub struct RemovePlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The player, as their id in the competition is written.
    pub player: String,
    /// Where the player is a bye, its order in the competition, since every bye has the same id.
    pub bye_order: Option<i64>,
}

impl RemovePlayer {
    /// A removing of the competition's player `player`, or of the bye with the order
    /// `bye_order`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        bye_order: Option<i64>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
            bye_order,
        }
    }
}

impl Command for RemovePlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What removing a competition's player is done by.
pub struct RemovePlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RemovePlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemovePlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RemovePlayerHandler<E> {
    /// Removing the players of the competitions, kept in `competitions`, of the tournaments kept in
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

/// The player removed, once the tournament has said the reader may. Whether they can be, with
/// their games and in a knockout's draw, is the competition's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RemovePlayerHandler<E> {
    type Command = RemovePlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `CompetitionPlayerId::bye`, `Competition::remove_bye`,
    /// `Competition::remove_player` or `competition_managed_by` does, and each says why it does
    /// not.
    async fn handle(&self, command: &RemovePlayer) -> Result<(), Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "RemovePlayer.NoSuchTournament",
        )
        .await?;
        let id = CompetitionPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a competition player's id.",
            )
        })?;
        let at = command.stamp().requested_at();
        let removed = if id == CompetitionPlayerId::bye() {
            // A bye with no order said is one the competition does not have.
            let Some(order) = command.bye_order else {
                return Err(as_refusal(CompetitionError::NoSuchPlayer).into());
            };
            managed
                .competition
                .remove_bye(order, &managed.told, managed.by.account(), at)
        } else {
            // A player is named by their own id, which no one else has, so a bye's order sent
            // with it says nothing of them and is not asked about.
            managed
                .competition
                .remove_player(&id, &managed.told, managed.by.account(), at)
        };
        removed.map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(())
    }
}
