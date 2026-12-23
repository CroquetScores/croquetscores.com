//! Entering several of a tournament's players in one of its competitions at once. It is answered
//! with the ids they are given in the competition, in the order they were listed, and the players
//! who were not entered, each with why.

use std::borrow::Cow;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{
    CompetitionError, CompetitionPlayerId, CompetitionState, CompetitionType,
};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::validation_behaviour::request_invalid;
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by, enter_tournament_player,
};
use crate::ports::events::event_store::EventStore;

/// The most players one list may hold. The list is entered in one save, and each player is asked
/// about against every one already in the competition, so a list with no end would make the work
/// grow with the square of its length.
pub const MOST_PLAYERS_AT_ONCE: usize = 500;

/// What came of the list: the ids the players entered were given, in the order they were listed,
/// and the players who were not entered, each as the rule it broke and the place it was listed at
/// (`players.0` is the first). Nobody is left out without being said, so a caller that asked for
/// what can be entered need not work out who was skipped by comparing what it sent with what came
/// back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnterPlayersAnswer {
    /// The ids the players entered were given in the competition, in the order they were listed.
    pub entered: Vec<CompetitionPlayerId>,
    /// The players who were not entered.
    pub refused: Vec<BrokenRule>,
}

/// Entering several of a tournament's players in one of its competitions at once.
///
/// The list is entered whole or not at all, unless `enter_what_can` is so, which says the person
/// asking has been told which players cannot be entered and has chosen to enter the rest.
#[derive(Debug)]
pub struct EnterPlayers {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The tournament's players, as their ids are written, in the order listed.
    pub players: Vec<String>,
    /// Whether the players who can be entered are, where not all can be.
    pub enter_what_can: bool,
}

impl EnterPlayers {
    /// An entering of the tournament players `players` in the competition `competition`, asked
    /// for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        players: Vec<String>,
        enter_what_can: bool,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            players,
            enter_what_can,
        }
    }
}

impl Command for EnterPlayers {
    type Answer = EnterPlayersAnswer;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a list of players to be entered must be, asked on the way in: that there are some, and
/// not too many. Whether each is one the tournament has, and one the competition will take, is the
/// handler's to say, since only it has the tournament and the competition in hand.
#[derive(Debug, Default)]
pub struct EnterPlayersValidator;

impl CommandValidator for EnterPlayersValidator {
    type Command = EnterPlayers;

    fn validate(&self, command: &EnterPlayers) -> Vec<BrokenRule> {
        let code = if command.players.is_empty() {
            "EnterPlayers.PlayersMissing"
        } else if command.players.len() > MOST_PLAYERS_AT_ONCE {
            "EnterPlayers.TooManyPlayers"
        } else {
            return Vec::new();
        };
        vec![BrokenRule {
            code,
            fields: vec![Cow::Borrowed("players")],
        }]
    }
}

/// What entering a list of players is done by.
pub struct EnterPlayersHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for EnterPlayersHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EnterPlayersHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> EnterPlayersHandler<E> {
    /// Entering lists of the players of the tournaments kept in `tournaments` in their
    /// competitions, kept in `competitions`, as the accounts kept in `accounts` ask.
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

/// The players entered in the one competition as it stands in memory, which is saved once, so
/// that a player who cannot be entered leaves nobody entered: nothing was kept before it. Each is
/// entered after the ones before it, so a player listed twice is already in by the second time,
/// and a knockout's draw fills as the list goes.
///
/// Every player who cannot be entered is reported, not only the first, which is why their refusal
/// is caught here and the rest still asked. A bye is not listed, as it is entered one at a time,
/// and is refused as a player the tournament does not have, since the tournament has no such
/// player. They are refused as the validator's rules are, so that
/// the caller reads them the same way. Where `enter_what_can` is so, the players who can be are
/// entered and the rest left out, and said in the answer; where there are none, there is nothing
/// to enter, and it is refused as it would be whole or nothing.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for EnterPlayersHandler<E> {
    type Command = EnterPlayers;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `enter_tournament_player` or `competition_managed_by` does, and each
    /// says why it does not.
    async fn handle(&self, command: &EnterPlayers) -> Result<EnterPlayersAnswer, Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "EnterPlayers.NoSuchTournament",
        )
        .await?;
        // What holds for the whole list rather than for one player in it, and so is asked once,
        // before any player is: the players of a losers knockout are put there as the matches they
        // lose are decided, so nobody is entered in one by hand, whoever is listed. Asked of each
        // player instead, a list of players the tournament does not have would be refused player
        // by player, as if putting the list right would let it in.
        if matches!(managed.told, CompetitionType::Knockout { losers: true, .. }) {
            return Err(as_refusal(CompetitionError::PlayersSetAutomatically).into());
        }
        let at = command.stamp().requested_at();
        let mut entered = Vec::new();
        let mut refused = Vec::new();
        for (place, written) in command.players.iter().enumerate() {
            let outcome = TournamentPlayerId::from_str(written)
                .map_err(as_refusal)
                .and_then(|player| {
                    let id = CompetitionPlayerId::mint();
                    enter_tournament_player(
                        &managed.tournament,
                        &mut managed.competition,
                        &id,
                        &player,
                        None,
                        &managed.told,
                        managed.by.account(),
                        at,
                    )
                    .map(|()| id)
                });
            match outcome {
                Ok(id) => entered.push(id),
                Err(refusal) => refused.push(BrokenRule {
                    code: refusal.code(),
                    fields: vec![Cow::Owned(format!("players.{place}"))],
                }),
            }
        }
        if !refused.is_empty() && (!command.enter_what_can || entered.is_empty()) {
            return Err(Box::new(request_invalid(refused)));
        }
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(EnterPlayersAnswer { entered, refused })
    }
}
