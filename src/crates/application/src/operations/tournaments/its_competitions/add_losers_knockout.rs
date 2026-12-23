//! Adding a knockout to a tournament that takes the losers of a round of another of its knockouts:
//! its name, the knockout, and the round. It is answered with the new competition's id.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::id::IdError;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::keep_losers_knockouts_in_step;
use crate::operations::tournaments::its_competitions::add_knockout::name_of;
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, broken_as, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// Adding a knockout that takes the losers of a round of another.
#[derive(Debug)]
pub struct AddLosersKnockout {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What it is called, as it was typed.
    pub name: String,
    /// The knockout whose losers it takes, as its id is written.
    pub from: String,
    /// The round of that knockout it takes losers from, the first being 0.
    pub round: f64,
}

impl AddLosersKnockout {
    /// An adding of the knockout `name`, taking the losers of the round `round` of the knockout
    /// `from`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        name: impl Into<String>,
        from: impl Into<String>,
        round: f64,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            name: name.into(),
            from: from.into(),
            round,
        }
    }
}

impl Command for AddLosersKnockout {
    type Answer = CompetitionId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

fn from_of(written: &str) -> Result<CompetitionId, &'static str> {
    CompetitionId::from_str(written).map_err(IdError::code)
}

/// What a losers knockout to be added must carry, asked on the way in: a competition's name, and
/// the id of the knockout it takes losers from, every rule broken named, in that order. Which
/// rounds that knockout has is the tournament's to say.
#[derive(Debug, Default)]
pub struct AddLosersKnockoutValidator;

impl CommandValidator for AddLosersKnockoutValidator {
    type Command = AddLosersKnockout;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `name_of` does, and it says why it does not.
    fn validate(&self, command: &AddLosersKnockout) -> Vec<BrokenRule> {
        [
            broken_as("name", name_of(&command.name)),
            broken_as("from", from_of(&command.from)),
        ]
        .concat()
    }
}

/// What adding a losers knockout is done by.
pub struct AddLosersKnockoutHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddLosersKnockoutHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddLosersKnockoutHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddLosersKnockoutHandler<E> {
    /// Adding losers knockouts to the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, putting the losers already out into the competitions kept in
    /// `competitions`.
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

/// The losers knockout added to the tournament under a new id, which is the answer. Whether the
/// account may add it, whether the knockout is one with that round, and what the tournament asks of
/// its competitions, are the tournament's to refuse. Matches of that round may be decided already,
/// so their losers are put in as soon as it is added, rather than waiting for the next game, so
/// that adding it late loses nobody; that is done after the tournament is saved, and nothing it
/// refuses undoes the adding.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddLosersKnockoutHandler<E> {
    type Command = AddLosersKnockout;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Where
    /// `keep_losers_knockouts_in_step` does, as it says. Otherwise never in practice: only where
    /// `Tournament::add_losers_knockout` or `name_of` does, and each says why it does not.
    async fn handle(&self, command: &AddLosersKnockout) -> Result<CompetitionId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddLosersKnockout.NoSuchTournament",
        )
        .await?;
        let at = command.stamp().requested_at();
        let id = CompetitionId::mint();
        let from = from_of(&command.from).map_err(as_refusal)?;
        // Played and counted as the knockout it takes losers from, so no rules are said of it.
        tournament
            .add_losers_knockout(
                &id,
                &name_of(&command.name).map_err(as_refusal)?,
                &from,
                command.round,
                None,
                &by,
                at,
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        keep_losers_knockouts_in_step(
            &self.competitions,
            &tournament,
            &from,
            by.account(),
            at,
            None,
        )
        .await?;
        Ok(id)
    }
}
