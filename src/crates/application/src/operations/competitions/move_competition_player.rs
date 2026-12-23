//! Moving one of a competition's players up or down a place among those who have not withdrawn, or
//! straight to a place in the competition's order.
//! Called so, rather than moving a player, so that it is not taken for moving a tournament's
//! player, which puts the player in the tournament's order and not in a competition's.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    CompetitionError, CompetitionPlayerId, CompetitionState,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::competitions::competition_operations::{
    CompetitionAskedAbout, competition_managed_by,
};
use crate::ports::events::event_store::EventStore;

/// Moving one of a competition's players up or down a place, or to a place.
#[derive(Debug)]
pub struct MoveCompetitionPlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
    /// The player, as their id in the competition is written.
    pub player: String,
    /// Which way they are moved: `up`, `down` or `to` a place, and nothing else, as it was
    /// written.
    pub direction: String,
    /// Where the player is a bye, its order in the competition, since every bye has the same id.
    pub bye_order: Option<i64>,
    /// The place they are moved to, the first being 1, counting every entry, byes and withdrawn
    /// players among them. Read only where the way is `to`: up and down need none, and a place
    /// sent with them says nothing of where they go.
    pub place: Option<i64>,
}

/// The way a competition's player is moved: a place up or down, or to a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    By(Direction),
    To(i64),
}

// The way `command` says, or the code of the rule it breaks: a way that is none of up, down and
// to, or to with no place said.
fn way_of(command: &MoveCompetitionPlayer) -> Result<Way, &'static str> {
    if command.direction == "to" {
        return command
            .place
            .map(Way::To)
            .ok_or("MoveCompetitionPlayer.NoSuchPlace");
    }
    command
        .direction
        .parse::<Direction>()
        .map(Way::By)
        .map_err(|_| "MoveCompetitionPlayer.NoSuchDirection")
}

impl MoveCompetitionPlayer {
    /// A moving of the competition's player `player`, or of the bye with the order `bye_order`,
    /// the way `direction`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        competition: impl Into<String>,
        player: impl Into<String>,
        direction: impl Into<String>,
        bye_order: Option<i64>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            competition: competition.into(),
            player: player.into(),
            direction: direction.into(),
            bye_order,
            place: None,
        }
    }

    /// The same moving, to the place `place`, which a move `to` a place reads.
    #[must_use]
    pub fn to_place(self, place: Option<i64>) -> Self {
        Self { place, ..self }
    }
}

impl Command for MoveCompetitionPlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Asked on the way in: that the way to move is up or down, read as moving a team reads it, or to
/// a place, as the field `direction`; and that a move to a place says the place, as the field
/// `place`.
#[derive(Debug, Default)]
pub struct MoveCompetitionPlayerValidator;

impl CommandValidator for MoveCompetitionPlayerValidator {
    type Command = MoveCompetitionPlayer;

    fn validate(&self, command: &MoveCompetitionPlayer) -> Vec<BrokenRule> {
        match way_of(command) {
            Ok(_) => Vec::new(),
            Err(code) => vec![BrokenRule {
                code,
                fields: vec![if code == "MoveCompetitionPlayer.NoSuchPlace" {
                    "place".into()
                } else {
                    "direction".into()
                }],
            }],
        }
    }
}

/// What moving a competition's player is done by.
pub struct MoveCompetitionPlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for MoveCompetitionPlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MoveCompetitionPlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> MoveCompetitionPlayerHandler<E> {
    /// Moving the players of the competitions, kept in `competitions`, of the tournaments kept in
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

/// The player moved, once the tournament has said the reader may. Where they go and what order
/// they are given are the competition's to say.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for MoveCompetitionPlayerHandler<E> {
    type Command = MoveCompetitionPlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `CompetitionPlayerId::bye`, `Competition::move_bye`,
    /// `Competition::move_player`, `Competition::place_bye`, `Competition::place_player` or
    /// `competition_managed_by` does, and each says why it does not.
    async fn handle(&self, command: &MoveCompetitionPlayer) -> Result<(), Failure> {
        let mut managed = competition_managed_by(
            &self.tournaments,
            &self.accounts,
            &self.competitions,
            CompetitionAskedAbout {
                account: &command.account,
                tournament: &command.tournament,
                competition: &command.competition,
            },
            "MoveCompetitionPlayer.NoSuchTournament",
        )
        .await?;
        let id = CompetitionPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a competition player's id.",
            )
        })?;
        // Up, down or to a place said, and nothing else, once the validator has let it in;
        // refused as it would have been where nothing asked first.
        let way = way_of(command).map_err(|code| {
            Refused::new(
                code,
                "A competition's player moves up, down, or to the place said.",
            )
        })?;
        let at = command.stamp().requested_at();
        let moved = if id == CompetitionPlayerId::bye() {
            // A bye with no order said is one the competition does not have.
            let Some(order) = command.bye_order else {
                return Err(as_refusal(CompetitionError::NoSuchPlayer).into());
            };
            match way {
                Way::By(direction) => managed.competition.move_bye(
                    order,
                    direction,
                    &managed.told,
                    managed.by.account(),
                    at,
                ),
                Way::To(place) => managed.competition.place_bye(
                    order,
                    place,
                    &managed.told,
                    managed.by.account(),
                    at,
                ),
            }
        } else {
            // A player is named by their own id, which no one else has, so a bye's order sent
            // with it says nothing of them and is not asked about.
            match way {
                Way::By(direction) => managed.competition.move_player(
                    &id,
                    direction,
                    &managed.told,
                    managed.by.account(),
                    at,
                ),
                Way::To(place) => managed.competition.place_player(
                    &id,
                    place,
                    &managed.told,
                    managed.by.account(),
                    at,
                ),
            }
        };
        moved.map_err(as_refusal)?;
        let mut root = AggregateRoot::from(managed.competition);
        self.competitions.save(&mut root).await?;
        Ok(())
    }
}
