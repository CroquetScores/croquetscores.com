//! Anonymising players a person asked to have their name taken off, in every tournament the
//! administrator chose them in, and taking the name out of the commentaries and notes chosen
//! (`anonymise_players.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::anonymisings::anonymising::{
    AnonymisedChoice, AnonymisedWriting, Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::anonymised_player::{PairSide, anonymised_name_of};
use croquetscores_domain::tournaments::commentary::CommentaryId;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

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
    /// The side of a pair that is the person, as `first` or `second`, so that only that side is
    /// anonymised; nothing to anonymise the player whole.
    pub side: Option<String>,
}

/// The most a comment may be, in characters: room for an email and the messages quoted beneath it.
pub const MOST_COMMENT: usize = 20_000;

/// What takes a name out of the commentaries and notes chosen, as it is taken out of the writing of
/// an anonymised player's tournament (`infrastructure/player_event_anonymising.feature`): in their
/// events and as they are read, in the transaction the command is carried out in.
#[async_trait]
pub trait TakesNameOutOfWriting: Send + Sync + 'static {
    /// Whether there is a commentary `id`.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has_commentary(&self, id: &CommentaryId) -> Result<bool, Failure>;

    /// Whether there is a note `id`, deleted or not.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has_note(&self, id: &ManagerNoteId) -> Result<bool, Failure>;

    /// `name`, written out whole, as `becomes` wherever `commentaries` and `notes` say it.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn take_out(
        &self,
        commentaries: &[CommentaryId],
        notes: &[ManagerNoteId],
        name: &str,
        becomes: &str,
    ) -> Result<(), Failure>;
}

/// Anonymising the players chosen. It names the account the reader is signed in to, every player
/// chosen, the commentaries and notes chosen with the name to take out of them, and the
/// administrator's comment. Only an administrator can ask: anybody else is refused with
/// `Account.NotAnAdministrator`.
pub struct AnonymisePlayers {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The players chosen, in the order they were chosen.
    pub players: Vec<ChosenPlayer>,
    /// The commentaries chosen to have the name taken out of them, each as its id is written.
    pub commentaries: Vec<String>,
    /// The notes chosen to have the name taken out of them, each as its id is written.
    pub notes: Vec<String>,
    /// The name to take out of the commentaries and notes chosen, as it was searched for.
    pub name: String,
    /// What the administrator wrote of it, a copy of the email that asked for it among it.
    pub comment: String,
}

// Written out so that the comment and the name, which name the person who asked, reach no log.
impl std::fmt::Debug for AnonymisePlayers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnonymisePlayers")
            .field("stamp", &self.stamp)
            .field("account", &self.account)
            .field("players", &self.players)
            .field("commentaries", &self.commentaries)
            .field("notes", &self.notes)
            .finish_non_exhaustive()
    }
}

impl AnonymisePlayers {
    /// An anonymising of `players`, with `comment`, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        players: Vec<ChosenPlayer>,
        comment: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            players,
            commentaries: Vec::new(),
            notes: Vec::new(),
            name: String::new(),
            comment: comment.into(),
        }
    }

    /// The anonymising, taking `name` out of `commentaries` and `notes` as well.
    #[must_use]
    pub fn with_writing(
        mut self,
        commentaries: Vec<String>,
        notes: Vec<String>,
        name: impl Into<String>,
    ) -> Self {
        self.commentaries = commentaries;
        self.notes = notes;
        self.name = name.into();
        self
    }

    fn chose_writing(&self) -> bool {
        !self.commentaries.is_empty() || !self.notes.is_empty()
    }
}

impl Command for AnonymisePlayers {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What an anonymising must be, asked on the way in: somebody or something chosen, a name to take
/// out of the writing chosen, and a comment that says something and is not too long. Whether each is a player of their tournament is the handler's to
/// say, since only it has the tournaments in hand.
#[derive(Debug, Default)]
pub struct AnonymisePlayersValidator;

impl CommandValidator for AnonymisePlayersValidator {
    type Command = AnonymisePlayers;

    fn validate(&self, command: &AnonymisePlayers) -> Vec<BrokenRule> {
        let mut broken = Vec::new();
        if command.players.is_empty() && !command.chose_writing() {
            broken.push(BrokenRule {
                code: "AnonymisePlayers.NobodyChosen",
                fields: vec!["players".into()],
            });
        }
        if command.chose_writing() && command.name.trim().is_empty() {
            broken.push(BrokenRule {
                code: "AnonymisePlayers.NameMissing",
                fields: vec!["name".into()],
            });
        }
        if command.comment.trim().is_empty() {
            broken.push(BrokenRule {
                code: "AnonymisePlayers.CommentMissing",
                fields: vec!["comment".into()],
            });
        } else if command.comment.chars().count() > MOST_COMMENT {
            broken.push(BrokenRule {
                code: "AnonymisePlayers.CommentTooLong",
                fields: vec!["comment".into()],
            });
        }
        broken
    }
}

/// What anonymising players is done by.
pub struct AnonymisePlayersHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    anonymisings: Arc<AggregateRepository<AnonymisingState, E>>,
    writing: Arc<dyn TakesNameOutOfWriting>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AnonymisePlayersHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnonymisePlayersHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AnonymisePlayersHandler<E> {
    /// Changing the tournaments kept in `tournaments`, as the administrators among `accounts` ask,
    /// taking the name out of the writing chosen by `writing`, and keeping each anonymising in
    /// `anonymisings`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        anonymisings: Arc<AggregateRepository<AnonymisingState, E>>,
        writing: Arc<dyn TakesNameOutOfWriting>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            anonymisings,
            writing,
        }
    }

    // The commentaries and notes `command` chose, each refused where there is no such thing, so that
    // nothing is done before all of them are found.
    async fn writing_chosen(
        &self,
        command: &AnonymisePlayers,
    ) -> Result<AnonymisedWriting, Failure> {
        let mut writing = AnonymisedWriting::default();
        for written in &command.commentaries {
            let commentary: CommentaryId = id_of(written, "commentary")?;
            if !self.writing.has_commentary(&commentary).await? {
                return Err(Box::new(Refused::new(
                    "AnonymisePlayers.NoSuchCommentary",
                    "There is no such commentary.",
                )));
            }
            writing.commentaries.push(commentary);
        }
        for written in &command.notes {
            let note: ManagerNoteId = id_of(written, "note")?;
            if !self.writing.has_note(&note).await? {
                return Err(Box::new(Refused::new(
                    "AnonymisePlayers.NoSuchNote",
                    "There is no such note.",
                )));
            }
            writing.notes.push(note);
        }
        Ok(writing)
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

// The side of a pair `chosen` names, refused where it is written as no side is.
fn side_of(chosen: &ChosenPlayer) -> Result<Option<PairSide>, Failure> {
    chosen
        .side
        .as_deref()
        .map(|written| {
            PairSide::from_written(written).ok_or_else(|| {
                Box::new(Refused::new(
                    "AnonymisePlayers.NoSuchSide",
                    "A side of a pair is first or second.",
                )) as Failure
            })
        })
        .transpose()
}

/// Every tournament is found and every player in it anonymised before any is kept, so that a player
/// that cannot be found refuses the whole of it before anything is written; the command's
/// transaction holds the rest, so that the players chosen are anonymised together or not at all,
/// and the anonymising is kept if and only if they are.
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
        let mut anonymised = Vec::with_capacity(command.players.len());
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
            let id: TournamentId = tournament.id().clone();
            match &chosen.team {
                None => {
                    let player: TournamentPlayerId = id_of(&chosen.player, "player")?;
                    match side_of(chosen)? {
                        None => tournament.anonymise_player(&player, &by, at),
                        Some(side) => tournament.anonymise_pair_side(&player, side, &by, at),
                    }
                    .map_err(as_refusal)?;
                    anonymised.push(AnonymisedChoice::OfTournament {
                        tournament: id,
                        player,
                    });
                }
                Some(team) => {
                    // A team's players are never pairs, so a side of one is no side of anything.
                    if chosen.side.is_some() {
                        return Err(Box::new(Refused::new(
                            "AnonymisePlayers.NotAPair",
                            "A team's player has no sides to anonymise.",
                        )));
                    }
                    let team: TeamId = id_of(team, "team")?;
                    let player: TeamPlayerId = id_of(&chosen.player, "player")?;
                    tournament
                        .anonymise_team_player(&team, &player, &by, at)
                        .map_err(as_refusal)?;
                    anonymised.push(AnonymisedChoice::OfTeam {
                        tournament: id,
                        team,
                        player,
                    });
                }
            }
        }
        let writing = self.writing_chosen(command).await?;
        for (_, tournament) in &mut changed {
            self.tournaments.save(tournament).await?;
        }
        let id = AnonymisingId::mint();
        // One name for the person in everything this anonymising takes it out of.
        if !writing.is_empty() {
            self.writing
                .take_out(
                    &writing.commentaries,
                    &writing.notes,
                    command.name.trim(),
                    &anonymised_name_of(id.uuid()),
                )
                .await?;
        }
        let mut anonymising = Anonymising::recording(
            id,
            &anonymised,
            &writing,
            &command.comment,
            by.account(),
            at,
        );
        self.anonymisings.save(&mut anonymising).await?;
        Ok(())
    }
}
