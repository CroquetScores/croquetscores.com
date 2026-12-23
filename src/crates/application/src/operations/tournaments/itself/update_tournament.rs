//! Changing what a tournament is: the account the reader is signed in to, who changes it, the
//! tournament, and everything it is to be, said again.

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::telling_the_administrator::{
    Change, tell_of_notable_tournament,
};
use crate::operations::tournaments::itself::tournament_operations::{
    DetailsGiven, TournamentRequest, TournamentsWith, asked_by, broken_by_tournament, taken_for,
    tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// Changing what a tournament is.
#[derive(Debug)]
pub struct UpdateTournament {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// Everything it is to be. The website is not among it: a tournament keeps the one it was
    /// created on.
    pub details: TournamentRequest,
}

impl UpdateTournament {
    /// A changing of what a tournament is, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        details: TournamentRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            details,
        }
    }
}

impl Command for UpdateTournament {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What an update of a tournament must carry, asked on the way in, as creating one asks it.
#[derive(Debug, Default)]
pub struct UpdateTournamentValidator;

impl CommandValidator for UpdateTournamentValidator {
    type Command = UpdateTournament;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`). Where `broken_by_tournament` does, as it says.
    fn validate(&self, command: &UpdateTournament) -> Vec<BrokenRule> {
        broken_by_tournament(&command.details, "UpdateTournament.NoSuchCountry")
    }
}

/// What changing a tournament is done by.
pub struct UpdateTournamentHandler<E: EventStore<Event = Event>> {
    with: TournamentsWith<E>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for UpdateTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpdateTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> UpdateTournamentHandler<E> {
    /// Changing tournaments with `with`.
    #[must_use]
    pub fn new(with: TournamentsWith<E>) -> Self {
        Self { with }
    }
}

/// Changing what a tournament is, as one of its managers asks. It keeps its address unless the
/// year it starts or its sport changes, and is then found at the first address no other tournament
/// has ever been found at. The administrator is told of a change to a notable tournament.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for UpdateTournamentHandler<E> {
    type Command = UpdateTournament;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `EventStore::append_events` does, as each says an
    /// implementation may. Where the domain's tables of countries are not ones that make countries,
    /// which is a fault in them (`Countries::there_are`). Where `DetailsGiven::new` does, as it
    /// says. Otherwise never in practice: only where `Tournament::address`,
    /// `Tournament::international`, `Tournament::name`, `Tournament::national`,
    /// `Tournament::website` or `Tournament::update` does, and each says why it does not.
    async fn handle(&self, command: &UpdateTournament) -> Result<(), Failure> {
        let by = asked_by(&self.with.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.with.tournaments,
            &command.tournament,
            "UpdateTournament.NoSuchTournament",
        )
        .await?;
        let given = DetailsGiven::new(&command.details)?;
        let taken = taken_for(
            self.with.addresses.as_ref(),
            &given.details(),
            tournament.id(),
        )
        .await?;
        let at = command.stamp().requested_at();
        tournament
            .update(
                &given.details(),
                &|address| taken.contains(&address.to_string()),
                &by,
                at,
            )
            .map_err(as_refusal)?;
        // An update that changed nothing recorded nothing, and has nothing to tell: the email is of
        // a change made, not of a form sent again.
        let changed = !tournament.recorded().is_empty();
        self.with.tournaments.save(&mut tournament).await?;
        if changed {
            tell_of_notable_tournament(
                self.with.queue.as_ref(),
                &self.with.administrator_email_address,
                &tournament,
                Change::Edited,
                at,
            )
            .await?;
        }
        Ok(())
    }
}
