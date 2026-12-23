//! Archiving one of a tournament's competitions, of whatever kind, whether or not it has games,
//! which are kept with it.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, TestPlayed, TournamentState,
};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;
use crate::ports::tournaments::games::Games;

/// Archiving one of a tournament's competitions.
#[derive(Debug)]
pub struct ArchiveCompetition {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

impl ArchiveCompetition {
    /// An archiving of the competition `competition`, asked for at `requested_at`.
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

impl Command for ArchiveCompetition {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What archiving a competition is done by.
pub struct ArchiveCompetitionHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ArchiveCompetitionHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArchiveCompetitionHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ArchiveCompetitionHandler<E> {
    /// Archiving the competitions of the tournaments kept in `tournaments`, as the accounts kept
    /// in `accounts` ask, with what has been played in a test asked of `games`.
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

/// The competition archived as the tournament allows it. A block, a knockout or a Swiss is archived
/// with its games, so they are not asked about; a test is not archived once a match of it has
/// started, and what has been played in one is the games' to say, since the tournament does not
/// keep its competitions' games. Whether the account may archive it, whether the tournament has
/// it, and whether a knockout in use takes its losers, are the tournament's to refuse.
///
/// A test's games are asked before the tournament refuses anything, since only the tournament
/// knows what it would refuse and in what order.
///
/// Nothing ties what the games said to what is saved: a game recorded while this request is
/// underway is appended to the test, not the tournament, so neither request is refused, and a
/// test can be archived under a game the games did not see. Closing it would take the request's
/// transaction serializable, or a lock both requests take, which is a change to every command and
/// not to this one.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ArchiveCompetitionHandler<E> {
    type Command = ArchiveCompetition;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::archive_competition` does, and it says why it does not.
    async fn handle(&self, command: &ArchiveCompetition) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ArchiveCompetition.NoSuchTournament",
        )
        .await?;
        let id = CompetitionId::from_str(&command.competition).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The competition asked about is not a competition's id.",
            )
        })?;
        let is_a_test = tournament.competitions().into_iter().any(|each| {
            each.reference.id() == &id && matches!(each.shape, CompetitionShape::Test { .. })
        });
        // Only a test turns on what has been played, so nothing else reads its games for it.
        let played = if is_a_test {
            self.games.played_in(tournament.id(), &id).await?
        } else {
            TestPlayed::default()
        };
        tournament
            .archive_competition(&id, &played, &by, command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(())
    }
}
