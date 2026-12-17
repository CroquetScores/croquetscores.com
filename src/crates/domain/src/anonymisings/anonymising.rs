//! What an administrator anonymising players leaves of it: which players, which commentaries and
//! notes had the name taken out of them, by whom, when, and their comment, which holds a copy of the
//! email that asked for it (`record.feature`).
//!
//! It is kept under its own id, as an aggregate of its own rather than a part of any tournament,
//! because the comment names the person who asked, and a tournament's events are read on its pages
//! and copied to the public repository: put there, the comment would put back the name the
//! anonymising took away.
//!
//! Whether a comment was written, and how long it may be, is asked by the application before any
//! player is anonymised: an anonymising keeps what it is given.

mod id;

pub use id::{AnonymisingId, AnonymisingKind};

use std::fmt;
use std::str::FromStr;

use crate::accounts::account::AccountId;
use crate::aggregate_root::{AggregateRoot, State};
use crate::events::{Event, PlayersAnonymised, WritingAnonymised};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::commentary::CommentaryId;
use crate::tournaments::manager_note::ManagerNoteId;
use crate::tournaments::team::TeamId;
use crate::tournaments::team_player::TeamPlayerId;
use crate::tournaments::tournament::TournamentId;
use crate::tournaments::tournament_player::TournamentPlayerId;

/// Every reason an anonymising is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnonymisingError {
    /// A stream that did not begin by recording the anonymising is not an anonymising's.
    NotRecorded,
    /// A kept event says something an anonymising cannot be made from: an id or a moment that is
    /// not one, or lists of players of different lengths. Not a code of its own: nothing else
    /// refuses it.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl AnonymisingError {
    /// The code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotRecorded => "Anonymising.NotRecorded",
            Self::Unreadable { .. } => "Anonymising.Unreadable",
        }
    }
}

impl fmt::Display for AnonymisingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for AnonymisingError {}

/// A player anonymised, named as they were chosen: by their tournament, their team where they
/// played for one, and their own id, and by nothing they were called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnonymisedChoice {
    /// A tournament's own player.
    OfTournament {
        /// The tournament they played in.
        tournament: TournamentId,
        /// The player.
        player: TournamentPlayerId,
    },
    /// A player of one of a tournament's teams.
    OfTeam {
        /// The tournament they played in.
        tournament: TournamentId,
        /// The team they played for.
        team: TeamId,
        /// The player.
        player: TeamPlayerId,
    },
}

impl AnonymisedChoice {
    /// The tournament they played in.
    #[must_use]
    pub fn tournament(&self) -> &TournamentId {
        match self {
            Self::OfTournament { tournament, .. } | Self::OfTeam { tournament, .. } => tournament,
        }
    }

    /// The team they played for, or nothing for a tournament's own player.
    #[must_use]
    pub fn team(&self) -> Option<&TeamId> {
        match self {
            Self::OfTournament { .. } => None,
            Self::OfTeam { team, .. } => Some(team),
        }
    }

    /// The player's id, as it is written.
    #[must_use]
    pub fn player(&self) -> String {
        match self {
            Self::OfTournament { player, .. } => player.to_string(),
            Self::OfTeam { player, .. } => player.to_string(),
        }
    }
}

/// The commentaries and notes an anonymising took the name out of, each by its own id, and by
/// nothing of the name, which the comment says already.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnonymisedWriting {
    /// The commentaries, in the order they were chosen.
    pub commentaries: Vec<CommentaryId>,
    /// The notes, in the order they were chosen.
    pub notes: Vec<ManagerNoteId>,
}

impl AnonymisedWriting {
    /// Whether nothing was chosen.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commentaries.is_empty() && self.notes.is_empty()
    }
}

/// What an anonymising is, as recording it leaves it.
#[derive(Default)]
pub struct AnonymisingState {
    comment: Option<String>,
    players: Vec<AnonymisedChoice>,
    writing: AnonymisedWriting,
    recorded_at: Option<ReadOnlyDate>,
    recorded_by: Option<AccountId>,
}

// Written out so that the comment, which names the person who asked, reaches no log.
impl fmt::Debug for AnonymisingState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AnonymisingState")
            .field("players", &self.players)
            .field("writing", &self.writing)
            .field("recorded_at", &self.recorded_at)
            .field("recorded_by", &self.recorded_by)
            .finish_non_exhaustive()
    }
}

fn unreadable(what: &str, why: impl fmt::Display) -> AnonymisingError {
    AnonymisingError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn choice_of(
    tournament: &str,
    team: &str,
    player: &str,
) -> Result<AnonymisedChoice, AnonymisingError> {
    let tournament =
        TournamentId::from_str(tournament).map_err(|why| unreadable("a tournament", why.code()))?;
    // An empty team is a tournament's own player, since the lists are read a place at a time.
    if team.is_empty() {
        let player = TournamentPlayerId::from_str(player)
            .map_err(|why| unreadable("a player", why.code()))?;
        Ok(AnonymisedChoice::OfTournament { tournament, player })
    } else {
        let team = TeamId::from_str(team).map_err(|why| unreadable("a team", why.code()))?;
        let player =
            TeamPlayerId::from_str(player).map_err(|why| unreadable("a player", why.code()))?;
        Ok(AnonymisedChoice::OfTeam {
            tournament,
            team,
            player,
        })
    }
}

impl State for AnonymisingState {
    type Event = Event;
    type Kind = AnonymisingKind;
    type Error = AnonymisingError;

    fn apply(&mut self, event: &Event) -> Result<(), AnonymisingError> {
        // The two events of an anonymising's stream, and any other is passed over without a word.
        let anonymised = match event {
            Event::PlayersAnonymised(anonymised) => anonymised,
            Event::WritingAnonymised(writing) => return self.apply_writing(writing),
            _ => return Ok(()),
        };
        let count = anonymised.tournament_ids.len();
        if anonymised.team_ids.len() != count || anonymised.player_ids.len() != count {
            return Err(unreadable(
                "the players",
                "the tournaments, teams and players are not as many as each other",
            ));
        }
        // Read whole before any of it changes the anonymising, so that an event that cannot be
        // applied leaves it as it was.
        let players = anonymised
            .tournament_ids
            .iter()
            .zip(&anonymised.team_ids)
            .zip(&anonymised.player_ids)
            .map(|((tournament, team), player)| choice_of(tournament, team, player))
            .collect::<Result<Vec<_>, _>>()?;
        let recorded_at = ReadOnlyDate::from_str(&anonymised.occurred_at)
            .map_err(|why| unreadable("the moment", why.code()))?;
        let recorded_by = AccountId::from_str(&anonymised.created_by)
            .map_err(|why| unreadable("the account", why.code()))?;
        self.comment = Some(anonymised.comment.clone());
        self.players = players;
        self.recorded_at = Some(recorded_at);
        self.recorded_by = Some(recorded_by);
        Ok(())
    }
}

impl AnonymisingState {
    fn apply_writing(&mut self, writing: &WritingAnonymised) -> Result<(), AnonymisingError> {
        // Read whole before any of it changes the anonymising, as the players are.
        let commentaries = writing
            .commentary_ids
            .iter()
            .map(|id| {
                CommentaryId::from_str(id).map_err(|why| unreadable("a commentary", why.code()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let notes = writing
            .note_ids
            .iter()
            .map(|id| ManagerNoteId::from_str(id).map_err(|why| unreadable("a note", why.code())))
            .collect::<Result<Vec<_>, _>>()?;
        self.writing = AnonymisedWriting {
            commentaries,
            notes,
        };
        Ok(())
    }
}

/// What is kept of an administrator anonymising players.
pub type Anonymising = AggregateRoot<AnonymisingState>;

impl Anonymising {
    /// A new anonymising `id` of `players`, in the order they were chosen, and of `writing`, the
    /// commentaries and notes the name was taken out of, by `by` at `at`, with `comment` kept exactly
    /// as it was written. The writing is recorded second, and only where some was chosen, so that an
    /// anonymising recorded before writing could be chosen reads as one that chose none.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an anonymising can apply.
    #[must_use]
    pub fn recording(
        id: AnonymisingId,
        players: &[AnonymisedChoice],
        writing: &AnonymisedWriting,
        comment: &str,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Self {
        let mut anonymising = Self::new(id, AnonymisingState::default());
        anonymising.record(Event::PlayersAnonymised(PlayersAnonymised {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            comment: comment.to_owned(),
            tournament_ids: players
                .iter()
                .map(|chosen| chosen.tournament().to_string())
                .collect(),
            team_ids: players
                .iter()
                .map(|chosen| chosen.team().map_or_else(String::new, ToString::to_string))
                .collect(),
            player_ids: players.iter().map(AnonymisedChoice::player).collect(),
        }));
        if !writing.is_empty() {
            anonymising.record(Event::WritingAnonymised(WritingAnonymised {
                created_by: by.to_string(),
                occurred_at: at.to_iso_string(),
                commentary_ids: writing
                    .commentaries
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
                note_ids: writing.notes.iter().map(ToString::to_string).collect(),
            }));
        }
        anonymising
    }

    /// The anonymising `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Anonymising.Unreadable` where an event says something an anonymising cannot be made from,
    /// and `Anonymising.NotRecorded` where the stream did not begin by recording it.
    pub fn from_stream(id: AnonymisingId, events: &[Event]) -> Result<Self, AnonymisingError> {
        let anonymising = Self::rebuilt_from(id, AnonymisingState::default(), events)?;
        if anonymising.state().comment.is_none() {
            return Err(AnonymisingError::NotRecorded);
        }
        Ok(anonymising)
    }

    // Every anonymising's stream begins by recording it, which `recording` and `from_stream` see to.
    const RECORDED: &'static str = "an anonymising's stream begins by recording it";

    /// What the administrator wrote of it, exactly as they wrote it.
    ///
    /// # Panics
    ///
    /// Never: an anonymising is made by recording it, or rebuilt from a stream that did.
    #[must_use]
    pub fn comment(&self) -> &str {
        self.state().comment.as_deref().expect(Self::RECORDED)
    }

    /// The players anonymised, in the order they were chosen.
    #[must_use]
    pub fn players(&self) -> &[AnonymisedChoice] {
        &self.state().players
    }

    /// The commentaries and notes the name was taken out of, in the order they were chosen.
    #[must_use]
    pub fn writing(&self) -> &AnonymisedWriting {
        &self.state().writing
    }

    /// When it was recorded.
    ///
    /// # Panics
    ///
    /// Never: see `comment`.
    #[must_use]
    pub fn recorded_at(&self) -> ReadOnlyDate {
        self.state().recorded_at.expect(Self::RECORDED)
    }

    /// The account of the administrator who recorded it.
    ///
    /// # Panics
    ///
    /// Never: see `comment`.
    #[must_use]
    pub fn recorded_by(&self) -> &AccountId {
        self.state().recorded_by.as_ref().expect(Self::RECORDED)
    }
}
