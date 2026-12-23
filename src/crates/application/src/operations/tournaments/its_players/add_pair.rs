//! Adding a doubles pair to a tournament, made from two of its players. It is answered with the
//! pair's id, which is a player's id, and the name it was given.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentError, TournamentState};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerCode, TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::pair_name::pair_name;
use croquetscores_domain::tournaments::value_objects::pair_representing::pair_representing;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, refuse_unless_it_may_be_changed, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// The pair that was made: its id, which is a player's, and its name, so that whoever asked can
/// say which pair was made without making the name again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedPair {
    /// The pair's id, as a player of the tournament.
    pub id: TournamentPlayerId,
    /// What the pair is called, made from the names of the two.
    pub name: String,
}

/// Adding a doubles pair to a tournament.
#[derive(Debug)]
pub struct AddPair {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The first player of the pair, as their id in the tournament is written.
    pub first: String,
    /// The second player of the pair, as their id in the tournament is written.
    pub second: String,
}

impl AddPair {
    /// A pairing of the players `first` and `second`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        first: impl Into<String>,
        second: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            first: first.into(),
            second: second.into(),
        }
    }
}

impl Command for AddPair {
    type Answer = AddedPair;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a pair must be, asked on the way in: two players, and not the same one twice, which is
/// named as the field `second`, so that a page shows it beside the second player. Whether each
/// is a player the tournament has is the handler's to say, since only it has the tournament in
/// hand.
#[derive(Debug, Default)]
pub struct AddPairValidator;

impl CommandValidator for AddPairValidator {
    type Command = AddPair;

    fn validate(&self, command: &AddPair) -> Vec<BrokenRule> {
        if command.first == command.second {
            vec![BrokenRule {
                code: "AddPair.SamePlayerTwice",
                fields: vec!["second".into()],
            }]
        } else {
            Vec::new()
        }
    }
}

/// What adding a pair is done by.
pub struct AddPairHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddPairHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddPairHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddPairHandler<E> {
    /// Adding pairs to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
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

// The tournament's player `written`, where it has them and has not set them aside. An id that is
// no player's id names no player the tournament has, so it is refused as one that is not there
// rather than with the id's own code. One set aside is in no competition until they are restored.
fn player_to_pair<'a>(
    tournament: &'a Tournament,
    written: &str,
) -> Result<&'a TournamentPlayer, Failure> {
    let player = TournamentPlayerId::from_str(written)
        .ok()
        .and_then(|id| {
            tournament
                .players()
                .into_iter()
                .find(|player| *player.id() == id)
        })
        .ok_or_else(|| -> Failure { as_refusal(TournamentError::NoSuchPlayer).into() })?;
    if player.archived() {
        return Err(as_refusal(TournamentPlayerCode::Archived.as_str()).into());
    }
    Ok(player)
}

/// The pair added as adding a player adds one, so that what the tournament asks of any player's
/// name is asked of the pair's, and the two it is made of are left as they are. What the pair
/// represents is made from what the two do.
///
/// The tournament is asked who may first, and then which players it has, so that a reader who may
/// not is never told who they are.
///
/// A pair is a player and nothing more: nothing links it to the two it was made of, so correcting
/// or archiving one of them later leaves the pair as it was made. Keeping the link would mean a
/// pair that changes under its manager, and every list of players would have to say which players
/// are pairs. A pair is a player that may itself be paired.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddPairHandler<E> {
    type Command = AddPair;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_player` does, and it says why it does not.
    async fn handle(&self, command: &AddPair) -> Result<AddedPair, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddPair.NoSuchTournament",
        )
        .await?;
        refuse_unless_it_may_be_changed(&tournament, &by)?;
        let first = player_to_pair(&tournament, &command.first)?;
        let second = player_to_pair(&tournament, &command.second)?;
        let id = TournamentPlayerId::mint();
        let name = pair_name(first.name().as_str(), second.name().as_str());
        let representing = pair_representing(first.representing(), second.representing());
        tournament
            .add_player(
                id.clone(),
                &TournamentPlayerDetails {
                    name: &name,
                    representing: representing.as_deref(),
                    handicap: None,
                    flag: None,
                    world_ranking_name: None,
                    // A pair is two players, so it is neither of their world ranking players.
                    world_ranking_player_id: None,
                },
                &by,
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.tournaments.save(&mut tournament).await?;
        Ok(AddedPair { id, name })
    }
}
