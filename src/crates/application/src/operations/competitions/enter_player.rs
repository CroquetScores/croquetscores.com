//! Entering a tournament's player in one of its competitions, or a bye in a knockout. It is
//! answered with the id the player is given in the competition.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by, enter_tournament_player,
};
use crate::ports::events::event_store::EventStore;

/// Entering a tournament's player in one of its competitions.
#[derive(Debug)]
pub struct EnterPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The tournament player, as their id is written: the one whose every digit is 0 for a bye.
    pub player: String,
    /// The place in the competition's order they are entered in, the first being 1, rather than
    /// where the tournament's order puts them; nothing to leave it to the tournament's order, or a
    /// bye to go last.
    pub place: Option<i64>,
}

impl EnterPlayer {
    /// An entering of the tournament player `player` in the competition `competition`, asked for
    /// at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
            place: None,
        }
    }

    /// The same entering, in the place `place` of the competition's order, or where it would go
    /// anyway where that is nothing.
    #[must_use]
    pub fn in_place(self, place: Option<i64>) -> Self {
        Self { place, ..self }
    }
}

impl Command for EnterPlayer {
    type Answer = CompetitionPlayerId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What entering a player is done by.
pub struct EnterPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for EnterPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EnterPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> EnterPlayerHandler<E> {
    /// Entering the players of the tournaments kept in `tournaments` in their competitions, kept
    /// in `competitions`, as the accounts kept in `accounts` ask.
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

/// The player entered as the tournament and the competition allow it, under a new id in the
/// competition, which is the answer. The tournament is asked first, since it knows who may and
/// which of its players there are, and it says the player's order, which the competition starts
/// them in unless a place in the competition's order is said. A bye is nobody, so the tournament has no such player to ask about, and it is answered
/// with the id in the competition whose every digit is 0.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for EnterPlayerHandler<E> {
    type Command = EnterPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `CompetitionPlayerId::bye`, `TournamentPlayerId::bye`,
    /// `Competition::enter_bye`, `enter_tournament_player` or `competition_managed_by` does, and
    /// each says why it does not.
    async fn handle(&self, command: &EnterPlayer) -> Result<CompetitionPlayerId, Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "EnterPlayer.NoSuchTournament",
        )
        .await?;
        let player = TournamentPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a tournament player's id.",
            )
        })?;
        let at = command.stamp().requested_at();
        let entered = if player == TournamentPlayerId::bye() {
            match command.place {
                Some(place) => managed.competition.enter_bye_in_place(
                    place,
                    &managed.told,
                    managed.by.account(),
                    at,
                ),
                None => managed
                    .competition
                    .enter_bye(&managed.told, managed.by.account(), at),
            }
            .map_err(as_refusal)?;
            CompetitionPlayerId::bye()
        } else {
            let entered = CompetitionPlayerId::mint();
            enter_tournament_player(
                &managed.tournament,
                &mut managed.competition,
                &entered,
                &player,
                command.place,
                &managed.told,
                managed.by.account(),
                at,
            )?;
            entered
        };
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(entered)
    }
}
