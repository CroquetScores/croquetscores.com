//! Adding a player to a tournament. It is answered with the new player's id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// What a request says a player is, each as it was typed: their name, and what they represent,
/// their handicap, the flag they fly and their world ranking name. With them, the world ranking
/// player that name was chosen as, if any, which is chosen rather than typed.
#[derive(Debug, Clone, Default)]
pub struct PlayerRequest {
    /// What they are called.
    pub name: String,
    /// The club, region or country they play for.
    pub representing: Option<String>,
    /// Their handicap as a reader would write it.
    pub handicap: Option<String>,
    /// The name of the flag they fly.
    pub flag: Option<String>,
    /// The name the world rankings know them by.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player their world ranking name was chosen as.
    pub world_ranking_player_id: Option<String>,
}

impl PlayerRequest {
    /// The request as the tournament is lent it.
    #[must_use]
    pub fn details(&self) -> TournamentPlayerDetails<'_> {
        TournamentPlayerDetails {
            name: &self.name,
            representing: self.representing.as_deref(),
            handicap: self.handicap.as_deref(),
            flag: self.flag.as_deref(),
            world_ranking_name: self.world_ranking_name.as_deref(),
            world_ranking_player_id: self.world_ranking_player_id.as_deref(),
        }
    }
}

/// Adding a player to a tournament.
#[derive(Debug)]
pub struct AddPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the player is.
    pub player: PlayerRequest,
}

impl AddPlayer {
    /// An adding of `player`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        player: PlayerRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            player,
        }
    }
}

impl Command for AddPlayer {
    type Answer = TournamentPlayerId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The rule `player` breaks of a player's own, as the field `player`, or nothing where it breaks
/// none: asked as making the player asks it, before the tournament says where they come.
///
/// # Panics
///
/// Never in practice: only where `TournamentPlayer::ensure_valid` does, and it says why it does
/// not.
#[must_use]
pub fn broken_by_player(player: &PlayerRequest) -> Vec<BrokenRule> {
    match TournamentPlayer::ensure_valid(&player.details()) {
        Ok(()) => Vec::new(),
        Err(broken) => vec![BrokenRule {
            code: broken.code(),
            fields: vec!["player".into()],
        }],
    }
}

/// What a player to be added must carry, asked on the way in: a person's name, a flag there is if
/// there is one, and a world ranking name that is one if there is one.
#[derive(Debug, Default)]
pub struct AddPlayerValidator;

impl CommandValidator for AddPlayerValidator {
    type Command = AddPlayer;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_player` does, and it says why it does not.
    fn validate(&self, command: &AddPlayer) -> Vec<BrokenRule> {
        broken_by_player(&command.player)
    }
}

/// What adding a player is done by.
pub struct AddPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddPlayerHandler<E> {
    /// Adding players to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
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

/// The player added to the tournament under a new id, which is the answer. Whether the account may
/// add one, and what the tournament asks of its players, are the tournament's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddPlayerHandler<E> {
    type Command = AddPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_player` does, and it says why it does not.
    async fn handle(&self, command: &AddPlayer) -> Result<TournamentPlayerId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddPlayer.NoSuchTournament",
        )
        .await?;
        let id = TournamentPlayerId::mint();
        tournament
            .add_player(
                id.clone(),
                &command.player.details(),
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(id)
    }
}
