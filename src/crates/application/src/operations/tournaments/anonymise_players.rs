//! Anonymising players a person asked to have their name taken off, in every tournament the
//! administrator chose them in (`anonymise_players.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentState};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::accounts::role_operations::administrator_asking;
use crate::operations::tournaments::tournament_operations::{asked_by, tournament_for};

/// A player chosen to be anonymised: a tournament's own player, or a player of one of its teams,
/// each as its id is written.
#[derive(Debug, Clone)]
pub struct ChosenPlayer {
    /// The tournament they played in.
    pub tournament: String,
    /// The team they played for, where the tournament is played by teams.
    pub team: Option<String>,
    /// The player.
    pub player: String,
}

/// Anonymising the players chosen. It names the account the reader is signed in to and every player
/// chosen. Only an administrator can ask: anybody else is refused with `Account.NotAnAdministrator`.
#[derive(Debug)]
pub struct AnonymisePlayers {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The players chosen, in the order they were chosen.
    pub players: Vec<ChosenPlayer>,
}

impl AnonymisePlayers {
    /// An anonymising of `players`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        players: Vec<ChosenPlayer>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            players,
        }
    }
}

impl Command for AnonymisePlayers {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What an anonymising must be, asked on the way in: somebody chosen. Whether each is a player of
/// their tournament is the handler's to say, since only it has the tournaments in hand.
#[derive(Debug, Default)]
pub struct AnonymisePlayersValidator;

impl CommandValidator for AnonymisePlayersValidator {
    type Command = AnonymisePlayers;

    fn validate(&self, command: &AnonymisePlayers) -> Vec<BrokenRule> {
        if command.players.is_empty() {
            vec![BrokenRule {
                code: "AnonymisePlayers.NobodyChosen",
                fields: vec!["players".into()],
            }]
        } else {
            Vec::new()
        }
    }
}

/// What anonymising players is done by.
pub struct AnonymisePlayersHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AnonymisePlayersHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnonymisePlayersHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AnonymisePlayersHandler<E> {
    /// Changing the tournaments kept in `tournaments`, as the administrators among `accounts` ask.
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

fn id_of<T: FromStr<Err = croquetscores_domain::id::IdError>>(
    written: &str,
    what: &str,
) -> Result<T, Failure> {
    T::from_str(written).map_err(|failure| {
        Box::new(Refused::new(
            failure.code(),
            format!("The {what} chosen is not written as one's id."),
        )) as Failure
    })
}

/// Every tournament is found and every player in it anonymised before any is kept, so that a player
/// that cannot be found refuses the whole of it before anything is written; the command's
/// transaction holds the rest, so that the players chosen are anonymised together or not at all.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AnonymisePlayersHandler<E> {
    type Command = AnonymisePlayers;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::anonymise_player` or `Tournament::anonymise_team_player`
    /// does, and each says why it does not.
    async fn handle(&self, command: &AnonymisePlayers) -> Result<(), Failure> {
        // Asked before any tournament is looked for, so that a reader who is not an administrator
        // is told nothing of which tournaments and players there are.
        administrator_asking(&self.accounts, &command.account).await?;
        let by = asked_by(&self.accounts, &command.account).await?;
        let at = command.stamp().requested_at();
        // Each tournament once, in the order it was first chosen, so that two players of one
        // tournament are one append.
        let mut changed: Vec<(String, Tournament)> = Vec::new();
        for chosen in &command.players {
            let found = changed
                .iter()
                .position(|(written, _)| *written == chosen.tournament);
            let place = if let Some(place) = found {
                place
            } else {
                let tournament = tournament_for(
                    &self.tournaments,
                    &chosen.tournament,
                    "AnonymisePlayers.NoSuchTournament",
                )
                .await?;
                changed.push((chosen.tournament.clone(), tournament));
                changed.len() - 1
            };
            let tournament = &mut changed[place].1;
            match &chosen.team {
                None => {
                    let player: TournamentPlayerId = id_of(&chosen.player, "player")?;
                    tournament
                        .anonymise_player(&player, &by, at)
                        .map_err(as_refusal)?;
                }
                Some(team) => {
                    let team: TeamId = id_of(team, "team")?;
                    let player: TeamPlayerId = id_of(&chosen.player, "player")?;
                    tournament
                        .anonymise_team_player(&team, &player, &by, at)
                        .map_err(as_refusal)?;
                }
            }
        }
        for (_, tournament) in &mut changed {
            self.tournaments.save(tournament).await?;
        }
        Ok(())
    }
}
