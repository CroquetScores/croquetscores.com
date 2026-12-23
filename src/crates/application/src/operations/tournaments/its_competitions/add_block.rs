//! Adding a block to a tournament: its name, what each of its matches is the best of, how many
//! rounds it is played in, how its players level on matches won are told apart, and how it is
//! played and counted. It is answered with the new competition's id.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, TournamentState};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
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

/// What a request says a block is, each as it was sent.
#[derive(Debug, Clone, Default)]
pub struct BlockRequest {
    /// What it is called.
    pub name: String,
    /// What each of its matches is the best of.
    pub best_of: f64,
    /// How many times each pair of its players meet.
    pub rounds: f64,
    /// How it is played and counted, or nothing to leave all of that to the tournament.
    pub rules: Option<CompetitionRulesSaid>,
    /// The code of how its players level on matches won are told apart, or nothing to leave that
    /// to what a block goes by unless it is told otherwise.
    pub tie_break: Option<String>,
}

/// Adding a block to a tournament.
#[derive(Debug)]
pub struct AddBlock {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the block is.
    pub block: BlockRequest,
}

impl AddBlock {
    /// An adding of `block`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        block: BlockRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            block,
        }
    }
}

impl Command for AddBlock {
    type Answer = CompetitionId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Every rule `block` breaks of its values' own, in the order a form asks them, so that a page can
/// show each beside its field: a competition's name, a best-of, a number of rounds, and a tie
/// break there is if one is said. Correcting a block asks the same.
///
/// # Panics
///
/// Never in practice: only where `CompetitionName::new` does, and it says why it does not.
#[must_use]
pub fn broken_by_block(block: &BlockRequest) -> Vec<BrokenRule> {
    [
        broken_as(
            "name",
            CompetitionName::new(&block.name).map_err(|broken| broken.code().as_str()),
        ),
        broken_as(
            "bestOf",
            BestOf::new(block.best_of).map_err(|broken| broken.code().as_str()),
        ),
        broken_as(
            "rounds",
            Rounds::new(block.rounds).map_err(|broken| broken.code().as_str()),
        ),
        block.tie_break.as_deref().map_or_else(Vec::new, |written| {
            broken_as(
                "tieBreak",
                TieBreak::from_str(written).map_err(|broken| broken.code().as_str()),
            )
        }),
    ]
    .concat()
}

/// What a block to be added must carry, asked on the way in.
#[derive(Debug, Default)]
pub struct AddBlockValidator;

impl CommandValidator for AddBlockValidator {
    type Command = AddBlock;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_block` does, and it says why it does not.
    fn validate(&self, command: &AddBlock) -> Vec<BrokenRule> {
        broken_by_block(&command.block)
    }
}

/// The values of `block` as the tournament is lent them.
///
/// # Errors
///
/// The code of the first rule a value breaks, which the validator has already refused, so never
/// in practice.
///
/// # Panics
///
/// Never in practice: only where `CompetitionName::new` does, and it says why it does not.
pub fn block_values(
    block: &BlockRequest,
) -> Result<(CompetitionName, BestOf, Rounds, Option<TieBreak>), &'static str> {
    Ok((
        CompetitionName::new(&block.name).map_err(|broken| broken.code().as_str())?,
        BestOf::new(block.best_of).map_err(|broken| broken.code().as_str())?,
        Rounds::new(block.rounds).map_err(|broken| broken.code().as_str())?,
        block
            .tie_break
            .as_deref()
            .map(TieBreak::from_str)
            .transpose()
            .map_err(|broken| broken.code().as_str())?,
    ))
}

/// What adding a block is done by.
pub struct AddBlockHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddBlockHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddBlockHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddBlockHandler<E> {
    /// Adding blocks to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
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

/// The block added to the tournament under a new id, which is the answer. Whether the account may
/// add one, and what the tournament asks of its competitions and their rules, are the
/// tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddBlockHandler<E> {
    type Command = AddBlock;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_block` or `block_values` does, and each says why it
    /// does not.
    async fn handle(&self, command: &AddBlock) -> Result<CompetitionId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddBlock.NoSuchTournament",
        )
        .await?;
        let block = &command.block;
        let (name, best_of, rounds, tie_break) = block_values(block).map_err(as_refusal)?;
        let id = CompetitionId::mint();
        tournament
            .add_block(
                &id,
                &name,
                best_of,
                rounds,
                block.rules.as_ref(),
                tie_break,
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
