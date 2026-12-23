//! Creating a tournament: the account the reader is signed in to, who creates it, the website the
//! request came to, and what the tournament is to be. It is answered with the new tournament's id
//! and the address it is found at, so that the reader can be taken to it.

use std::str::FromStr;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::telling_the_administrator::{
    Change, tell_of_notable_tournament, tell_of_possible_test_tournament,
};
use crate::operations::tournaments::itself::tournament_operations::{
    DetailsGiven, TournamentRequest, TournamentsWith, asked_by, broken_by_tournament, taken_for,
};
use crate::ports::events::event_store::EventStore;

/// Creating a tournament.
#[derive(Debug)]
pub struct CreateTournament {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The host the request came to, which the tournament is created on.
    pub website: String,
    /// What the tournament is to be.
    pub tournament: TournamentRequest,
}

impl CreateTournament {
    /// A creating of a tournament, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        website: impl Into<String>,
        tournament: TournamentRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            website: website.into(),
            tournament,
        }
    }
}

/// A tournament created: its id, and where it is found.
#[derive(Debug, Clone)]
pub struct CreatedTournament {
    /// Its id.
    pub id: TournamentId,
    /// Where it is found.
    pub address: TournamentAddress,
}

impl Command for CreateTournament {
    type Answer = CreatedTournament;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a tournament to be created must carry, asked on the way in: each value its own rules. What
/// the tournament asks of them together is its own to refuse.
#[derive(Debug, Default)]
pub struct CreateTournamentValidator;

impl CommandValidator for CreateTournamentValidator {
    type Command = CreateTournament;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Where the domain's tables of countries are not ones that make countries, which is a fault in
    /// them (`Countries::there_are`). Where `broken_by_tournament` does, as it says.
    fn validate(&self, command: &CreateTournament) -> Vec<BrokenRule> {
        broken_by_tournament(&command.tournament, "CreateTournament.NoSuchCountry")
    }
}

/// What creating a tournament is done by.
pub struct CreateTournamentHandler<E: EventStore<Event = Event>> {
    with: TournamentsWith<E>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for CreateTournamentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> CreateTournamentHandler<E> {
    /// Creating tournaments with `with`.
    #[must_use]
    pub fn new(with: TournamentsWith<E>) -> Self {
        Self { with }
    }
}

/// Creating a tournament, managed by whoever created it, on the website the request came to, at
/// the first address of its year, its sport and its name that no other tournament has ever been
/// found at. The administrator is told of it where it is notable or looks like a test.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for CreateTournamentHandler<E> {
    type Command = CreateTournament;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue` or `EventStore::append_events` does, as each says an
    /// implementation may. Where the domain's tables of countries are not ones that make countries,
    /// which is a fault in them (`Countries::there_are`). Where `DetailsGiven::new` does, as it
    /// says. Otherwise never in practice: only where `Tournament::address`, `Tournament::create`,
    /// `Tournament::international`, `Tournament::name`, `Tournament::national` or
    /// `Tournament::website` does, and each says why it does not.
    async fn handle(&self, command: &CreateTournament) -> Result<CreatedTournament, Failure> {
        let by = asked_by(&self.with.accounts, &command.account).await?;
        let id = TournamentId::mint();
        let given = DetailsGiven::new(&command.tournament)?;
        let website = Website::from_str(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "A tournament was asked for from no website of the site's.",
            )
        })?;
        let taken = taken_for(self.with.addresses.as_ref(), &given.details(), &id).await?;
        let at = command.stamp().requested_at();
        let mut tournament = Tournament::create(
            id.clone(),
            website,
            &given.details(),
            &|address| taken.contains(&address.to_string()),
            &by,
            at,
        )
        .map_err(as_refusal)?;
        self.with.tournaments.save(&mut tournament).await?;
        let queue = self.with.queue.as_ref();
        tell_of_notable_tournament(
            queue,
            &self.with.administrator_email_address,
            &tournament,
            Change::Added,
            at,
        )
        .await?;
        tell_of_possible_test_tournament(
            queue,
            &self.with.administrator_email_address,
            &tournament,
            at,
        )
        .await?;
        Ok(CreatedTournament {
            id,
            address: tournament.address().clone(),
        })
    }
}
