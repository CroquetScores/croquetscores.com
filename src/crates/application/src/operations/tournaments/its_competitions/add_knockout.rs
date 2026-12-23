//! Adding a knockout to a tournament: its name, the shape of its draw, and how it is played and
//! counted. It is answered with the new competition's id. Losers knockouts that take the losers of
//! its rounds can be added with it, and are kept or refused with it, as one change to the
//! tournament.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, TournamentState};
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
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

/// A losers knockout to be added with the knockout: its name, and the round whose losers it takes.
#[derive(Debug, Clone, Default)]
pub struct LosersKnockoutRequest {
    /// What it is called, as it was typed.
    pub name: String,
    /// The round of the knockout it takes losers from, the first being 0.
    pub round: f64,
}

/// What a request says a knockout is, each as it was sent.
#[derive(Debug, Clone, Default)]
pub struct KnockoutRequest {
    /// What it is called.
    pub name: String,
    /// How many places its draw has.
    pub places: f64,
    /// What each round is the best of, the first round first.
    pub rounds: Vec<f64>,
    /// How it is played and counted, or nothing to leave all of that to the tournament.
    pub rules: Option<CompetitionRulesSaid>,
    /// The losers knockouts to add with it, in the order they are added.
    pub losers: Vec<LosersKnockoutRequest>,
}

/// Adding a knockout to a tournament.
#[derive(Debug)]
pub struct AddKnockout {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the knockout is.
    pub knockout: KnockoutRequest,
}

impl AddKnockout {
    /// An adding of `knockout`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        knockout: KnockoutRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            knockout,
        }
    }
}

impl Command for AddKnockout {
    type Answer = CompetitionId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The competition's name `written` is, or the code of the rule it breaks.
///
/// # Errors
///
/// The code of the first rule `written` breaks as a competition's name.
///
/// # Panics
///
/// Never in practice: only where `CompetitionName::new` does, and it says why it does not.
pub(crate) fn name_of(written: &str) -> Result<CompetitionName, &'static str> {
    CompetitionName::new(written).map_err(|broken| broken.code().as_str())
}

pub(crate) fn draw_of(places: f64, rounds: &[f64]) -> Result<KnockoutDraw, &'static str> {
    KnockoutDraw::new(places, rounds).map_err(|broken| broken.code())
}

/// What a knockout to be added must carry, asked on the way in: a competition's name, a draw's
/// shape, and a competition's name for each losers knockout. Every rule broken is named, in that
/// order. Every losers knockout's name is on the one field, since the page shows them together.
#[derive(Debug, Default)]
pub struct AddKnockoutValidator;

impl CommandValidator for AddKnockoutValidator {
    type Command = AddKnockout;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `name_of` does, and it says why it does not.
    fn validate(&self, command: &AddKnockout) -> Vec<BrokenRule> {
        let knockout = &command.knockout;
        let mut broken = broken_as("name", name_of(&knockout.name));
        broken.extend(broken_as(
            "draw",
            draw_of(knockout.places, &knockout.rounds),
        ));
        for each in &knockout.losers {
            broken.extend(broken_as("losers", name_of(&each.name)));
        }
        broken
    }
}

/// What adding a knockout is done by.
pub struct AddKnockoutHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddKnockoutHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddKnockoutHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddKnockoutHandler<E> {
    /// Adding knockouts to the tournaments kept in `tournaments`, as the accounts kept in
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

/// The knockout added to the tournament under a new id, which is the answer, with its losers
/// knockouts. Whether the account may add them, and what the tournament asks of its competitions
/// and their rules, are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddKnockoutHandler<E> {
    type Command = AddKnockout;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_knockout`, `Tournament::add_losers_knockout` or
    /// `name_of` does, and each says why it does not.
    async fn handle(&self, command: &AddKnockout) -> Result<CompetitionId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddKnockout.NoSuchTournament",
        )
        .await?;
        let knockout = &command.knockout;
        let at = command.stamp().requested_at();
        let id = CompetitionId::mint();
        tournament
            .add_knockout(
                &id,
                &name_of(&knockout.name).map_err(as_refusal)?,
                &draw_of(knockout.places, &knockout.rounds).map_err(as_refusal)?,
                knockout.rules.as_ref(),
                &by,
                at,
            )
            .map_err(as_refusal)?;
        // Recorded on the one tournament before it is saved once, so that a losers knockout the
        // tournament refuses leaves the knockout unadded as well. Each is played and counted as
        // the knockout is, so no rules are said of it.
        for each in &knockout.losers {
            tournament
                .add_losers_knockout(
                    &CompetitionId::mint(),
                    &name_of(&each.name).map_err(as_refusal)?,
                    &id,
                    each.round,
                    None,
                    &by,
                    at,
                )
                .map_err(as_refusal)?;
        }
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
