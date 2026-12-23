//! Adding a Swiss to a tournament: its name, what each of its matches is the best of, and how it is
//! played and counted. It is answered with the new competition's id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, TournamentState};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, broken_as, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// What a request says a Swiss is, each as it was sent.
#[derive(Debug, Clone, Default)]
pub struct SwissRequest {
    /// What it is called.
    pub name: String,
    /// What each of its matches is the best of.
    pub best_of: f64,
    /// How it is played and counted, or nothing to leave all of that to the tournament.
    pub rules: Option<CompetitionRulesSaid>,
}

/// Adding a Swiss to a tournament.
#[derive(Debug)]
pub struct AddSwiss {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the Swiss is.
    pub swiss: SwissRequest,
}

impl AddSwiss {
    /// An adding of `swiss`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        swiss: SwissRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            swiss,
        }
    }
}

impl Command for AddSwiss {
    type Answer = CompetitionId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Every rule `swiss` breaks of its values' own, in the order a form asks them, so that a page can
/// show each beside its field: a competition's name and a best-of. Correcting a Swiss asks the
/// same.
///
/// # Panics
///
/// Never in practice: only where `CompetitionName::new` does, and it says why it does not.
#[must_use]
pub fn broken_by_swiss(swiss: &SwissRequest) -> Vec<BrokenRule> {
    [
        broken_as(
            "name",
            CompetitionName::new(&swiss.name).map_err(|broken| broken.code().as_str()),
        ),
        broken_as(
            "bestOf",
            BestOf::new(swiss.best_of).map_err(|broken| broken.code().as_str()),
        ),
    ]
    .concat()
}

/// The values of `swiss` as the tournament is lent them.
///
/// # Errors
///
/// The code of the first rule a value breaks, which the validator has already refused, so never
/// in practice.
///
/// # Panics
///
/// Never in practice: only where `CompetitionName::new` does, and it says why it does not.
pub fn swiss_values(swiss: &SwissRequest) -> Result<(CompetitionName, BestOf), &'static str> {
    Ok((
        CompetitionName::new(&swiss.name).map_err(|broken| broken.code().as_str())?,
        BestOf::new(swiss.best_of).map_err(|broken| broken.code().as_str())?,
    ))
}

/// What a Swiss to be added must carry, asked on the way in.
#[derive(Debug, Default)]
pub struct AddSwissValidator;

impl CommandValidator for AddSwissValidator {
    type Command = AddSwiss;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_swiss` does, and it says why it does not.
    fn validate(&self, command: &AddSwiss) -> Vec<BrokenRule> {
        broken_by_swiss(&command.swiss)
    }
}

/// What adding a Swiss is done by.
pub struct AddSwissHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddSwissHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddSwissHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddSwissHandler<E> {
    /// Adding Swisses to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
    /// ask.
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

/// The Swiss added to the tournament under a new id, which is the answer. Whether the account may
/// add one, and what the tournament asks of its competitions and their rules, are the
/// tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddSwissHandler<E> {
    type Command = AddSwiss;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_swiss` or `swiss_values` does, and each says why it
    /// does not.
    async fn handle(&self, command: &AddSwiss) -> Result<CompetitionId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddSwiss.NoSuchTournament",
        )
        .await?;
        let swiss = &command.swiss;
        let (name, best_of) = swiss_values(swiss).map_err(as_refusal)?;
        let id = CompetitionId::mint();
        tournament
            .add_swiss(
                &id,
                &name,
                best_of,
                swiss.rules.as_ref(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
