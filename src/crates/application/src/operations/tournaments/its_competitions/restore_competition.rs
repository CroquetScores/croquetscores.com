//! Restoring one of a tournament's archived competitions, of whatever kind. A losers knockout
//! restored is brought into step with the knockout it takes losers from.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::tournament::{CompetitionShape, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::keep_losers_knockouts_in_step;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// Restoring one of a tournament's archived competitions.
#[derive(Debug)]
pub struct RestoreCompetition {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

impl RestoreCompetition {
    /// A restoring of the competition `competition`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
        }
    }
}

impl Command for RestoreCompetition {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What restoring a competition is done by.
pub struct RestoreCompetitionHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for RestoreCompetitionHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RestoreCompetitionHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> RestoreCompetitionHandler<E> {
    /// Restoring the competitions of the tournaments kept in `tournaments`, as the accounts kept
    /// in `accounts` ask, putting the losers a losers knockout missed into the competitions kept
    /// in `competitions`.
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

/// The competition restored as the tournament allows it. Whether the account may restore it,
/// whether the tournament has it, whether a test's teams are in use, and whether a losers
/// knockout's source is, are the tournament's to refuse. A losers knockout missed the games
/// decided in its source while it was archived, since an archived one is not carried to, so the
/// losers it missed are put in once it is restored; that is done after the tournament is saved,
/// and nothing it refuses undoes the restoring.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for RestoreCompetitionHandler<E> {
    type Command = RestoreCompetition;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Where
    /// `keep_losers_knockouts_in_step` does, as it says. Otherwise never in practice: only where
    /// `Tournament::restore_competition` does, and it says why it does not.
    async fn handle(&self, command: &RestoreCompetition) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "RestoreCompetition.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let at = command.stamp().requested_at();
        tournament
            .restore_competition(&id, &by, at)
            .map_err(as_refusal)?;
        // Only one that was archived is restored, and only one restored can have missed anything:
        // restoring one that is not records nothing, of the tournament or of any competition.
        let restored = !tournament.recorded().is_empty();
        self.tournaments.save(&mut tournament).await?;
        let source = tournament
            .competitions()
            .into_iter()
            .find_map(|each| match &each.shape {
                CompetitionShape::Knockout {
                    losers_of: Some(losers_of),
                    ..
                } if each.reference.id() == &id => Some(losers_of.competition_id.clone()),
                _ => None,
            });
        if let (true, Some(source)) = (restored, source) {
            keep_losers_knockouts_in_step(
                &self.competitions,
                &tournament,
                &source,
                by.account(),
                at,
                None,
            )
            .await?;
        }
        Ok(())
    }
}
