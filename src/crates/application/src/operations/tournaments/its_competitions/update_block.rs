//! Correcting one of a tournament's blocks: its name, what each of its matches is the best of and
//! the rounds it is played in, said again, and the tie break it goes by and how it is played and
//! counted, where they are said.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::add_block::{
    BlockRequest, block_values, broken_by_block,
};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// Correcting one of a tournament's blocks.
#[derive(Debug)]
pub struct UpdateBlock {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The block, as its id is written.
    pub competition: String,
    /// What the block is to be. A tie break not said leaves the one it goes by, and rules not
    /// said leave how it is played and counted.
    pub block: BlockRequest,
}

impl UpdateBlock {
    /// A correcting of the block `competition` to `block`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        block: BlockRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            block,
        }
    }
}

impl Command for UpdateBlock {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a block corrected must carry, asked on the way in, as adding one asks it.
#[derive(Debug, Default)]
pub struct UpdateBlockValidator;

impl CommandValidator for UpdateBlockValidator {
    type Command = UpdateBlock;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_block` does, and it says why it does not.
    fn validate(&self, command: &UpdateBlock) -> Vec<BrokenRule> {
        broken_by_block(&command.block)
    }
}

/// What correcting a block is done by.
pub struct UpdateBlockHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateBlockHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateBlockHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateBlockHandler<E> {
    /// Correcting blocks of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, with whether a block has any game kept asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            games,
        }
    }
}

/// The block corrected as the tournament allows it. Whether it has any game kept is the games' to
/// say, since the tournament does not keep its competitions' games; whether the account may correct
/// it, whether the tournament has it and it is a block in use, what the tournament asks of its
/// competitions' names, and whether its rules may change as said are the tournament's to refuse.
///
/// The games are asked before the tournament refuses anything, since only the tournament knows
/// what it would refuse and in what order.
///
/// Nothing ties what the games said to what is saved: a block's first game recorded while this
/// request is underway is appended to the block, not the tournament, so neither request is
/// refused, and the block is switched to or from Advantage with a game kept. Closing it would
/// take the request's transaction serializable, or a lock both requests take, which is a change
/// to every command and not to this one.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateBlockHandler<E> {
    type Command = UpdateBlock;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::update_block` or `block_values` does, and each says why it
    /// does not.
    async fn handle(&self, command: &UpdateBlock) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdateBlock.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let block = &command.block;
        let (name, best_of, rounds, tie_break) = block_values(block).map_err(as_refusal)?;
        // Only a change to whether it is Advantage turns on its games, and only an update that
        // says its rules can make one, so an update that says none does not read them.
        let has_games = match block.rules {
            Some(_) => self.games.has_any_in(tournament.id(), &id).await?,
            None => false,
        };
        tournament
            .update_block(
                &id,
                &name,
                best_of,
                rounds,
                has_games,
                block.rules.as_ref(),
                tie_break,
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
