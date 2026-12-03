//! Creating a tournament: the account the reader is signed in to, who creates it, the website the
//! request came to, and what the tournament is to be. It is answered with the new tournament's id
//! and the address it is found at, so that the reader can be taken to it.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::email_queue::EmailQueue;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::operations::tournaments::telling_the_administrator::{
    Change, tell_of_notable_tournament, tell_of_possible_test_tournament,
};
use crate::operations::tournaments::tournament_operations::{
    DetailsGiven, TournamentAddresses, TournamentRequest, asked_by, broken_by_tournament, taken_for,
};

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
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing`, as every command is.
    pub fn new(
        account: &str,
        website: &str,
        tournament: TournamentRequest,
        requested_at: Option<ReadOnlyDate>,
    ) -> Result<Self, Refused> {
        Ok(Self {
            stamp: Stamp::new(requested_at, None)?,
            account: account.to_owned(),
            website: website.to_owned(),
            tournament,
        })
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

    fn validate(&self, command: &CreateTournament) -> Vec<BrokenRule> {
        broken_by_tournament(&command.tournament, "CreateTournament.NoSuchCountry")
    }
}

/// What creating a tournament is done with.
pub struct CreatingWith<E: EventStore<Event = Event>> {
    /// Where tournaments are kept.
    pub tournaments: Arc<AggregateRepository<TournamentState, E>>,
    /// Where accounts are kept, for the account asking.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// Every address a tournament has been found at.
    pub addresses: Arc<dyn TournamentAddresses>,
    /// Where the administrator's emails are queued.
    pub queue: Arc<dyn EmailQueue>,
    /// Who is told of a national or an international tournament, and of one whose name suggests
    /// it was only a test.
    pub administrator_email_address: String,
}

/// What creating a tournament is done by.
pub struct CreateTournamentHandler<E: EventStore<Event = Event>> {
    with: CreatingWith<E>,
}

impl<E: EventStore<Event = Event>> CreateTournamentHandler<E> {
    /// Creating tournaments with `with`.
    #[must_use]
    pub fn new(with: CreatingWith<E>) -> Self {
        Self { with }
    }
}

/// Creating a tournament, managed by whoever created it, on the website the request came to, at
/// the first address of its year, its sport and its name that no other tournament has ever been
/// found at. The administrator is told of it where it is notable or looks like a test.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for CreateTournamentHandler<E> {
    type Command = CreateTournament;

    async fn handle(&self, command: &CreateTournament) -> Result<CreatedTournament, Failure> {
        let by = asked_by(&self.with.accounts, &command.account).await?;
        let id = TournamentId::mint();
        let given = DetailsGiven::from(&command.tournament)?;
        let website = Website::from(&command.website).map_err(|failure| {
            Refused::new(
                failure.code(),
                "A tournament was asked for from no website of the site's.",
            )
        })?;
        let taken = taken_for(self.with.addresses.as_ref(), &given, &id).await?;
        let at = command.stamp().requested_at();
        let mut tournament = Tournament::create(
            id.clone(),
            website,
            &given.details(),
            &|address| taken.contains(&address.to_string()),
            &by,
            at,
        )
        .map_err(|failure| failure.code())?;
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
