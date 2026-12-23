//! Correcting one of a tournament's knockouts: its name and the shape of its draw, said again, and
//! how it is played and counted, where that is said.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::add_knockout::{draw_of, name_of};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, broken_as, tournament_for,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// Correcting one of a tournament's knockouts.
#[derive(Debug)]
pub struct UpdateKnockout {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The knockout, as its id is written.
    pub competition: String,
    /// What it is to be called.
    pub name: String,
    /// How many places its draw is to have.
    pub places: f64,
    /// What each round is to be the best of, the first round first.
    pub rounds: Vec<f64>,
    /// How it is to be played and counted, or nothing to leave that as it is.
    pub rules: Option<CompetitionRulesSaid>,
}

impl UpdateKnockout {
    /// A correcting of the knockout `competition` to be called `name`, with a draw of `places`
    /// places whose rounds are the best of `rounds`, asked for at `requested_at`.
    #[expect(
        clippy::too_many_arguments,
        reason = "a field of the command to an argument, as the other commands are made"
    )]
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        name: impl Into<String>,
        places: f64,
        rounds: Vec<f64>,
        rules: Option<CompetitionRulesSaid>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            name: name.into(),
            places,
            rounds,
            rules,
        }
    }
}

impl Command for UpdateKnockout {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a knockout corrected must carry, asked on the way in, as adding one asks it: a
/// competition's name and a draw's shape, every rule broken named, in that order.
#[derive(Debug, Default)]
pub struct UpdateKnockoutValidator;

impl CommandValidator for UpdateKnockoutValidator {
    type Command = UpdateKnockout;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `name_of` does, and it says why it does not.
    fn validate(&self, command: &UpdateKnockout) -> Vec<BrokenRule> {
        [
            broken_as("name", name_of(&command.name)),
            broken_as("draw", draw_of(command.places, &command.rounds)),
        ]
        .concat()
    }
}

/// What correcting a knockout is done by.
pub struct UpdateKnockoutHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateKnockoutHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateKnockoutHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateKnockoutHandler<E> {
    /// Correcting knockouts of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, with what has been played in a knockout asked of `games`.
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

/// The knockout corrected as the tournament allows it. What has been played in it is the games' to
/// say, since the tournament does not keep its competitions' games: whether the change moves a
/// player who has played, which rounds have a decided match and which a game, and, where the
/// update says its rules, whether it has any game kept. Whether the account may correct it,
/// whether the tournament has it and it is a knockout in use, what the tournament asks of its
/// competitions' names, and what the draw and the rules may be changed to given what has been
/// played, are the tournament's to refuse.
///
/// The games are asked before the tournament refuses anything, since only the tournament knows
/// what it would refuse and in what order.
///
/// Nothing ties what the games said to what is saved: a game recorded while this request is
/// underway is appended to the knockout, not the tournament, so neither request is refused, and
/// the draw can be changed under a game the games did not see. Closing it would take the
/// request's transaction serializable, or a lock both requests take, which is a change to every
/// command and not to this one.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateKnockoutHandler<E> {
    type Command = UpdateKnockout;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` or `Games::knockout_rounds_played` does, as each says an
    /// implementation may. Otherwise never in practice: only where `Tournament::update_knockout` or
    /// `name_of` does, and each says why it does not.
    async fn handle(&self, command: &UpdateKnockout) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "UpdateKnockout.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let name = name_of(&command.name).map_err(as_refusal)?;
        let draw = draw_of(command.places, &command.rounds).map_err(as_refusal)?;
        // Only a change to whether it is Advantage turns on whether it has any game kept, and only
        // an update that says its rules can make one, so an update that says none does not read
        // them for it.
        let has_games = match command.rules {
            Some(_) => self.games.has_any_in(tournament.id(), &id).await?,
            None => false,
        };
        let moves = self
            .games
            .moves_a_player_who_has_played(tournament.id(), &id, &draw)
            .await?;
        let played = self
            .games
            .knockout_rounds_played(tournament.id(), &id)
            .await?;
        tournament
            .update_knockout(
                &id,
                &name,
                &draw,
                moves,
                &played,
                has_games,
                command.rules.as_ref(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
