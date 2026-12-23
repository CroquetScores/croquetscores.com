//! Adding a game's score to one of a tournament's competitions.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::trim;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionState, GameId};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::advantage_scores::{
    ScoresAsked, Typed, given, names_hoops_or_targets, read_typed, scores_of_request,
};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_or_scored_by, game_player_written,
    keep_losers_knockouts_in_step,
};
use crate::ports::events::event_store::EventStore;

/// What a game says as it was chosen and typed: one to be added, or what a correction is to leave
/// one as, where a player not given is the game's own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameRequest {
    /// The winner, as their id in the competition is written, or, in a test, their id in their
    /// team.
    pub winner: Option<String>,
    /// The loser, written as the winner is.
    pub loser: Option<String>,
    /// The two scores, as they were typed, or, in an Advantage competition, the hoops each side
    /// made and its target.
    pub scores: ScoresAsked,
}

/// Adding a game's score to one of a tournament's competitions, answered with the id the game is
/// given.
#[derive(Debug)]
pub struct AddGame {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The game.
    pub game: GameRequest,
}

impl AddGame {
    /// An adding of `game` to the competition `competition`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        game: GameRequest,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            game,
        }
    }
}

impl Command for AddGame {
    type Answer = GameId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The rules a game's players and scores break that need nothing of the tournament, each about the
/// field it reads, so that a form can say each beside its own field: each part is given, each score
/// begins with a digit, and the winner and the loser are two players. A request that names any of
/// the hoops and targets is for an Advantage game, and is asked for all four in place of the scores;
/// whether the competition is one is for the tournament to say, once it has.
#[must_use]
pub fn broken_by_game(game: &GameRequest) -> Vec<BrokenRule> {
    let mut broken = Vec::new();
    let for_an_advantage_game = names_hoops_or_targets(&game.scores);
    let players = [
        (&game.winner, "Game.WinnerMissing", "winner"),
        (&game.loser, "Game.LoserMissing", "loser"),
    ];
    for ((player, missing, field), side) in players.into_iter().zip(sides_typed(&game.scores)) {
        if !given(player.as_deref()) {
            broken.push(BrokenRule {
                code: missing,
                fields: vec![field.into()],
            });
        }
        broken.extend(broken_by_side(for_an_advantage_game, &side));
    }
    if given(game.winner.as_deref()) && game.winner == game.loser {
        broken.push(BrokenRule {
            code: "Game.SamePlayer",
            fields: vec!["loser".into()],
        });
    }
    broken
}

// What a side typed, each part with the rule it breaks where it is missing and the field it is
// read from.
pub(crate) struct SideTyped<'a> {
    score: (&'a Option<String>, &'static str, &'static str),
    hoops: (&'a Option<Typed>, &'static str, &'static str),
    target: (&'a Option<Typed>, &'static str, &'static str),
}

// The winner's side, then the loser's.
pub(crate) fn sides_typed(scores: &ScoresAsked) -> [SideTyped<'_>; 2] {
    [
        SideTyped {
            score: (
                &scores.winner_score,
                "Game.WinnerScoreMissing",
                "winnerScore",
            ),
            hoops: (
                &scores.winner_hoops,
                "Game.WinnerHoopsMissing",
                "winnerHoops",
            ),
            target: (
                &scores.winner_target,
                "Game.WinnerTargetMissing",
                "winnerTarget",
            ),
        },
        SideTyped {
            score: (&scores.loser_score, "Game.LoserScoreMissing", "loserScore"),
            hoops: (&scores.loser_hoops, "Game.LoserHoopsMissing", "loserHoops"),
            target: (
                &scores.loser_target,
                "Game.LoserTargetMissing",
                "loserTarget",
            ),
        },
    ]
}

// The rules one side's scores break on the way in, whether a game is added or corrected: its hoops
// and target, for an Advantage game, or else its score, which must begin with a digit.
pub(crate) fn broken_by_side(for_an_advantage_game: bool, side: &SideTyped<'_>) -> Vec<BrokenRule> {
    let rule = |code: &'static str, field: &'static str| BrokenRule {
        code,
        fields: vec![field.into()],
    };
    if for_an_advantage_game {
        return [side.hoops, side.target]
            .into_iter()
            .filter(|(typed, _, _)| read_typed(typed.as_ref()).count.is_none())
            .map(|(_, missing, field)| rule(missing, field))
            .collect();
    }
    let (typed, missing, field) = side.score;
    match typed.as_deref() {
        Some(typed) if given(Some(typed)) => {
            // Whatever it goes on to say, a score begins with its number of points.
            if trim(typed).starts_with(|first: char| first.is_ascii_digit()) {
                Vec::new()
            } else {
                vec![rule("Score.NoPoints", field)]
            }
        }
        _ => vec![rule(missing, field)],
    }
}

/// Asked on the way in: what a game must be that needs nothing of the tournament
/// (`broken_by_game`). The rest, the website's marks and whether drawn games are allowed among it,
/// is the game's to ask once the tournament has said them.
#[derive(Debug, Default)]
pub struct AddGameValidator;

impl CommandValidator for AddGameValidator {
    type Command = AddGame;

    fn validate(&self, command: &AddGame) -> Vec<BrokenRule> {
        broken_by_game(&command.game)
    }
}

/// What adding a game is done by.
pub struct AddGameHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddGameHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddGameHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddGameHandler<E> {
    /// Adding games to the competitions, kept in `competitions`, of the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask.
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

/// The game added, by a manager or a scorer. The tournament says what kind of competition it is,
/// whether drawn games are allowed, whether it is Advantage, and which website's marks a score is
/// read with; what the competition refuses for them is the competition's to refuse.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddGameHandler<E> {
    type Command = AddGame;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Where
    /// `keep_losers_knockouts_in_step` does, as it says. Otherwise never in practice: only where
    /// `Tournament::website`, `Competition::add_game` or `competition_managed_or_scored_by` does,
    /// and each says why it does not.
    async fn handle(&self, command: &AddGame) -> Result<GameId, Failure> {
        let mut managed = competition_managed_or_scored_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "AddGame.NoSuchTournament",
        )
        .await?;
        let scores = scores_of_request(
            managed.rules.advantage,
            managed.tournament.website(),
            &command.game.scores,
        )
        .map_err(as_refusal)?;
        // Each is there, once the validator has let it in.
        let winner = game_player_written(command.game.winner.as_deref().unwrap_or(""))?;
        let loser = game_player_written(command.game.loser.as_deref().unwrap_or(""))?;
        let id = GameId::mint();
        let at = command.stamp().requested_at();
        managed
            .competition
            .add_game(
                &id,
                &winner,
                &loser,
                &scores,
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
        Ok(id)
    }
}
