//! Changing what a competition's player carries forward into it: what they won and lost before
//! it, counted in its standings.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForward, CarryForwardCounts,
};
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::{BrokenRule, from_broken};
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by,
};
use crate::ports::events::event_store::EventStore;

/// Changing what a competition's player carries forward.
#[derive(Debug)]
pub struct ChangeCarryForward {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The player, as their id in the competition is written.
    pub player: String,
    /// Every count, nothing where nothing is carried forward in it: a count left out is taken
    /// away.
    pub counts: CarryForwardCounts,
}

impl ChangeCarryForward {
    /// A changing of what the competition's player `player` carries forward to `counts`, asked
    /// for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        counts: CarryForwardCounts,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
            counts,
        }
    }
}

impl Command for ChangeCarryForward {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: each count a whole number from 0 up, where there is one. Every count
/// broken comes back, each about the count it is, so that a form can say each beside its own field.
#[derive(Debug, Default)]
pub struct ChangeCarryForwardValidator;

impl CommandValidator for ChangeCarryForwardValidator {
    type Command = ChangeCarryForward;

    fn validate(&self, command: &ChangeCarryForward) -> Vec<BrokenRule> {
        from_broken(CarryForward::check(&command.counts))
    }
}

/// What changing a carry forward is done by.
pub struct ChangeCarryForwardHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeCarryForwardHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeCarryForwardHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeCarryForwardHandler<E> {
    /// Changing what the players of the competitions, kept in `competitions`, of the tournaments
    /// kept in `tournaments` carry forward, as the accounts kept in `accounts` ask.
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

/// The carry forward changed, once the tournament has said the reader may. Whether the competition
/// has standings to carry it in, and whether the player can be given it, are the competition's to
/// say, as the tournament tells it what kind of competition it is.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeCarryForwardHandler<E> {
    type Command = ChangeCarryForward;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Competition::change_carry_forward` or `competition_managed_by` does,
    /// and each says why it does not.
    async fn handle(&self, command: &ChangeCarryForward) -> Result<(), Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "ChangeCarryForward.NoSuchTournament",
        )
        .await?;
        let id = CompetitionPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a competition player's id.",
            )
        })?;
        managed
            .competition
            .change_carry_forward(
                &id,
                command.counts,
                &managed.told,
                managed.by.account(),
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(())
    }
}
