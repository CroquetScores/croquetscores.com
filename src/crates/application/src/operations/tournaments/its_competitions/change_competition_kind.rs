//! Making one of a tournament's blocks, knockouts or Swisses another of the three: its name and the
//! shape of the kind it is made, said as adding one says them, and how it is played and counted,
//! where that is said.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::tournament::{
    CompetitionRulesSaid, CompetitionShape, KindToMake, TournamentState,
};
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::told_of;
use crate::operations::tournaments::its_competitions::add_block::{
    BlockRequest, block_values, broken_by_block,
};
use crate::operations::tournaments::its_competitions::add_knockout::{draw_of, name_of};
use crate::operations::tournaments::its_competitions::add_swiss::{
    SwissRequest, broken_by_swiss, swiss_values,
};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, broken_as, tournament_for,
};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// What a request says a knockout made of a block or a Swiss is, each as it was sent: what adding
/// one says, but for the knockouts that take its losers, which a knockout made of another kind has
/// none of.
#[derive(Debug, Clone, Default)]
pub struct KnockoutShapeRequest {
    /// What it is called.
    pub name: String,
    /// How many places its draw has.
    pub places: f64,
    /// What each round is the best of, the first round first.
    pub rounds: Vec<f64>,
    /// How it is played and counted, or nothing to leave that as it is.
    pub rules: Option<CompetitionRulesSaid>,
}

/// The kind a competition is to be made, and what it is to be as that kind. Only the three kinds
/// a competition can be made are here, so a request for any other cannot be put.
#[derive(Debug, Clone)]
pub enum KindRequest {
    /// A block, said as adding one says it.
    Block(BlockRequest),
    /// A knockout, said as adding one says it.
    Knockout(KnockoutShapeRequest),
    /// A Swiss, said as adding one says it.
    Swiss(SwissRequest),
}

/// Making one of a tournament's competitions another kind.
#[derive(Debug)]
pub struct ChangeCompetitionKind {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The kind it is to be made, and what it is to be.
    pub kind: KindRequest,
}

impl ChangeCompetitionKind {
    /// A making of the competition `competition` what `kind` says, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        kind: KindRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            kind,
        }
    }
}

impl Command for ChangeCompetitionKind {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a competition made another kind must carry, asked on the way in, as adding one of that
/// kind asks it.
#[derive(Debug, Default)]
pub struct ChangeCompetitionKindValidator;

impl CommandValidator for ChangeCompetitionKindValidator {
    type Command = ChangeCompetitionKind;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_block`, `broken_by_swiss` or `name_of` does, and
    /// each says why it does not.
    fn validate(&self, command: &ChangeCompetitionKind) -> Vec<BrokenRule> {
        match &command.kind {
            KindRequest::Block(block) => broken_by_block(block),
            KindRequest::Knockout(knockout) => [
                broken_as("name", name_of(&knockout.name)),
                broken_as("draw", draw_of(knockout.places, &knockout.rounds)),
            ]
            .concat(),
            KindRequest::Swiss(swiss) => broken_by_swiss(swiss),
        }
    }
}

/// The name, the kind and shape, and the rules `kind` says, as the tournament is lent them.
///
/// # Errors
///
/// The code of the first rule a value breaks, which the validator has already refused, so never
/// in practice.
fn kind_values(
    kind: &KindRequest,
) -> Result<(CompetitionName, KindToMake, Option<&CompetitionRulesSaid>), &'static str> {
    Ok(match kind {
        KindRequest::Block(block) => {
            let (name, best_of, rounds, tie_break) = block_values(block)?;
            (
                name,
                KindToMake::Block {
                    best_of,
                    rounds,
                    tie_break,
                },
                block.rules.as_ref(),
            )
        }
        KindRequest::Knockout(knockout) => (
            name_of(&knockout.name)?,
            KindToMake::Knockout {
                draw: draw_of(knockout.places, &knockout.rounds)?,
            },
            knockout.rules.as_ref(),
        ),
        KindRequest::Swiss(swiss) => {
            let (name, best_of) = swiss_values(swiss)?;
            (name, KindToMake::Swiss { best_of }, swiss.rules.as_ref())
        }
    })
}

/// What making a competition another kind is done by.
pub struct ChangeCompetitionKindHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeCompetitionKindHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeCompetitionKindHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeCompetitionKindHandler<E> {
    /// Making competitions of the tournaments kept in `tournaments` another kind, as the accounts
    /// kept in `accounts` ask, with the competitions' byes taken out of those kept in
    /// `competitions`, and whether a competition has any game kept asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
            games,
        }
    }
}

/// The competition made another kind as the tournament allows it. Whether it has any game kept is
/// the games' to say, since the tournament does not keep its competitions' games; whether the
/// account may change it, whether the tournament has it and it may be made that kind, and what
/// the tournament asks of its competitions' names and rules, are the tournament's to refuse.
///
/// A knockout made a block or a Swiss has its byes taken out in the same request: a bye is
/// nobody, and a block or a Swiss has no draw to put one in, so one left would be listed as a
/// player. The tournament and the competition are saved only once both have done what was asked,
/// so that a refusal of either leaves both as they were.
///
/// Nothing ties what the games said to what is saved: a game recorded while this request is
/// underway is appended to the competition and not the tournament, as it is when a competition is
/// switched to or from Advantage (`UpdateSwissHandler` says why that is left open).
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeCompetitionKindHandler<E> {
    type Command = ChangeCompetitionKind;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::change_competition_kind`, `Competition::remove_bye` or
    /// `kind_values` does, and each says why it does not.
    async fn handle(&self, command: &ChangeCompetitionKind) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ChangeCompetitionKind.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let (name, to, rules) = kind_values(&command.kind).map_err(as_refusal)?;
        let has_games = self.games.has_any_in(tournament.id(), &id).await?;
        // What the competition was, read before it is changed: its byes are taken out as the
        // knockout it was, since that is what entered them. A competition the tournament does not
        // have is refused by the tournament below.
        let was = told_of(&tournament, &id).ok();
        let was_a_knockout = tournament.competitions().into_iter().any(|found| {
            found.reference.id() == &id && matches!(found.shape, CompetitionShape::Knockout { .. })
        });
        let at = command.stamp().requested_at();
        tournament
            .change_competition_kind(&id, &name, &to, has_games, rules, &by, at)
            .map_err(as_refusal)?;
        let mut without_byes = None;
        if let (true, false, Some(was)) = (
            was_a_knockout,
            matches!(to, KindToMake::Knockout { .. }),
            was,
        ) && let Some(kept) = self.competitions.load(&id).await?
        {
            let mut competition = Competition::from(kept);
            for order in competition.bye_orders() {
                competition
                    .remove_bye(order, &was, by.account(), at)
                    .map_err(as_refusal)?;
            }
            without_byes = Some(AggregateRoot::from(competition));
        }
        self.tournaments.save(&mut tournament).await?;
        if let Some(competition) = &mut without_byes {
            self.competitions.save(competition).await?;
        }
        Ok(())
    }
}
