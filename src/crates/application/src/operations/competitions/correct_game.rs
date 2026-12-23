//! Correcting the score of a game entered wrongly in one of a tournament's competitions.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::add_game::{GameRequest, broken_by_side, sides_typed};
use crate::operations::competitions::advantage_scores::{
    names_hoops_or_targets, scores_of_request,
};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_or_scored_by, game_player_written, game_written,
    keep_losers_knockouts_in_step,
};
use crate::ports::events::event_store::EventStore;

/// Correcting a game entered wrongly: its scores, keeping its result, and its players where it
/// could be archived.
#[derive(Debug)]
pub struct CorrectGame {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The game, as its id is written.
    pub game: String,
    /// The game as it is to be: its scores as they were typed, and its players where they are to
    /// be others. A player not given is the game's own.
    pub corrected: GameRequest,
}

impl CorrectGame {
    /// A correcting of the game `game` of the competition `competition` to `corrected`, asked for
    /// at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        game: impl Into<String>,
        corrected: GameRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            game: game.into(),
            corrected,
        }
    }
}

impl Command for CorrectGame {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in, as it is of a game added: both scores are given, and each begins with a
/// digit, or, for an Advantage game, both sides' hoops and targets are given. The players are not
/// asked for, since a player not given is the game's own. The rest, the website's marks, whether
/// drawn games are allowed, and that the result is kept among it, is the game's to ask once the
/// tournament has said what it needs to.
#[derive(Debug, Default)]
pub struct CorrectGameValidator;

impl CommandValidator for CorrectGameValidator {
    type Command = CorrectGame;

    fn validate(&self, command: &CorrectGame) -> Vec<BrokenRule> {
        let scores = &command.corrected.scores;
        let for_an_advantage_game = names_hoops_or_targets(scores);
        sides_typed(scores)
            .iter()
            .flat_map(|side| broken_by_side(for_an_advantage_game, side))
            .collect()
    }
}

/// What correcting a game is done by.
pub struct CorrectGameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for CorrectGameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CorrectGameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> CorrectGameHandler<E> {
    /// Correcting the games of the competitions, kept in `competitions`, of the tournaments kept
    /// in `tournaments`, as the accounts kept in `accounts` ask.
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

/// The game corrected, by a manager or a scorer, whoever entered it, since a score is the
/// tournament's and not the scorer's. The tournament says whether drawn games are allowed, whether
/// the competition is Advantage, and which website's marks a score is read with; whether the game
/// can be corrected is the competition's and the game's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for CorrectGameHandler<E> {
    type Command = CorrectGame;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Where
    /// `keep_losers_knockouts_in_step` does, as it says. Otherwise never in practice: only where
    /// `Tournament::website`, `Competition::correct_game` or `competition_managed_or_scored_by`
    /// does, and each says why it does not.
    async fn handle(&self, command: &CorrectGame) -> Result<(), Failure> {
        let mut managed = competition_managed_or_scored_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "CorrectGame.NoSuchTournament",
        )
        .await?;
        let scores = scores_of_request(
            managed.rules.advantage,
            managed.tournament.website(),
            &command.corrected.scores,
        )
        .map_err(as_refusal)?;
        let id = game_written(&command.game)?;
        let player = |written: Option<&str>| written.map(game_player_written).transpose();
        let winner = player(command.corrected.winner.as_deref())?;
        let loser = player(command.corrected.loser.as_deref())?;
        // The competition takes both players or neither, so one not given is filled from the game
        // as it is. A game it does not have is left for it to refuse.
        let players = if winner.is_none() && loser.is_none() {
            None
        } else {
            managed
                .competition
                .games()
                .iter()
                .find(|game| game.id() == &id)
                .map(|game| {
                    (
                        winner.unwrap_or_else(|| game.winner().clone()),
                        loser.unwrap_or_else(|| game.loser().clone()),
                    )
                })
        };
        let at = command.stamp().requested_at();
        managed
            .competition
            .correct_game(
                &id,
                &scores,
                players.as_ref().map(|(winner, loser)| (winner, loser)),
                &managed.told,
                managed.rules.draws_allowed,
                managed.by.account(),
                at,
            )
            .map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        // What it did may have changed who lost a match, and so who the knockouts that take the
        // losers of its rounds have.
        keep_losers_knockouts_in_step(
            &self.competitions,
            &managed.tournament,
            &managed.id,
            managed.by.account(),
            at,
            Some(&Competition::from(root)),
        )
        .await?;
        Ok(())
    }
}
