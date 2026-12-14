//! One writer's account of a tournament as it is played: a title, and the comments
//! under it.
//!
//! It is kept under its own id, as an aggregate of its own rather than a part of its
//! tournament, since a tournament is read on every one of its pages and none of them
//! needs its commentaries but through the read model of them.
//!
//! Its writer is the account that started it, and the only account that may change its
//! title or add, edit or delete a comment in it. Whether its tournament is archived it
//! does not know, and whatever asks has asked the tournament first.

mod comment_id;
mod id;

pub use comment_id::{CommentId, CommentKind};
pub use id::{CommentaryId, CommentaryKind};

use std::fmt;
use std::str::FromStr;

use crate::accounts::account::AccountId;
use crate::aggregate_root::{AggregateRoot, State};
use crate::events::{
    CommentaryCommentAdded, CommentaryCommentDeleted, CommentaryCommentEdited, CommentaryStarted,
    CommentaryTitleChanged, Event,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::text::unicode::case::lowercase;
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::tournament::TournamentId;
use crate::tournaments::value_objects::comment_text::CommentText;
use crate::tournaments::value_objects::commentary_title::CommentaryTitle;

/// Every reason a commentary refuses what it is asked, or is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentaryError {
    /// Whoever asked is not the account that started the commentary.
    NotTheWriter,
    /// Another commentary of the tournament has the title, however it is capitalised.
    TitleTaken,
    /// The commentary has no such comment: it never had one, or has deleted it.
    NoSuchComment,
    /// A comment, deleted or not, has the id already.
    CommentAlreadyAdded,
    /// A stream that did not begin by starting the commentary is not a commentary's. The
    /// old site finds this out when something asks the commentary who wrote it, and
    /// throws. Not a code of the old site's.
    NotStarted,
    /// A kept event says something a commentary cannot be made from: an id, a title, a
    /// slug, an account or a moment that is not one. Not a code of the old site's, which
    /// throws a type error.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl CommentaryError {
    /// The code of the refusal, which is the old site's where it has one.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotTheWriter => "Commentary.NotTheWriter",
            Self::TitleTaken => "Commentary.TitleTaken",
            Self::NoSuchComment => "Commentary.NoSuchComment",
            Self::CommentAlreadyAdded => "Commentary.CommentAlreadyAdded",
            Self::NotStarted => "Commentary.NotStarted",
            Self::Unreadable { .. } => "Commentary.Unreadable",
        }
    }
}

impl fmt::Display for CommentaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CommentaryError {}

/// One comment in a commentary, as it reads now.
#[derive(Debug, Clone)]
pub struct Comment {
    /// Which comment it is, as an edit or a deletion says.
    pub id: CommentId,
    /// What it says.
    pub text: CommentText,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or nothing when it never has been.
    pub last_edited_at: Option<ReadOnlyDate>,
}

/// What the other commentaries on a commentary's tournament have taken, which none of
/// them may have twice: their titles, however capitalised, and their slugs. Told it by
/// whatever starts a commentary, from the read model of a tournament's commentaries.
#[derive(Debug, Clone, Default)]
pub struct CommentariesTaken {
    /// The titles, as they are written.
    pub titles: Vec<String>,
    /// The slugs.
    pub slugs: Vec<String>,
}

// Where the page that starts a commentary is found among the tournament's commentaries,
// which no commentary may be found at too.
const START_PAGE: &str = "create";

// A title is the same title however it is capitalised, as a reader takes it.
fn same_title(one: &str, other: &str) -> bool {
    lowercase(one) == lowercase(other)
}

fn refuse_a_title_taken(title: &CommentaryTitle, titles: &[String]) -> Result<(), CommentaryError> {
    if titles.iter().any(|other| same_title(other, title.as_str())) {
        return Err(CommentaryError::TitleTaken);
    }
    Ok(())
}

/// What a commentary is, as what has happened to it leaves it.
#[derive(Debug, Default)]
pub struct CommentaryState {
    writer: Option<AccountId>,
    tournament: Option<TournamentId>,
    title: Option<CommentaryTitle>,
    slug: Option<Slug>,
    // In the order they were written. A deleted comment is taken out, and its id kept in
    // `deleted`, so that no comment is ever added under it again.
    comments: Vec<Comment>,
    deleted: Vec<String>,
}

fn unreadable(what: &str, why: impl fmt::Display) -> CommentaryError {
    CommentaryError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn moment(written: &str) -> Result<ReadOnlyDate, CommentaryError> {
    ReadOnlyDate::from_str(written).map_err(|why| unreadable("the moment", why.code()))
}

fn comment_id(written: &str) -> Result<CommentId, CommentaryError> {
    CommentId::from_str(written).map_err(|why| unreadable("the comment", why.code()))
}

fn comment_text(written: &str) -> Result<CommentText, CommentaryError> {
    CommentText::new(written).map_err(|why| unreadable("the text", why))
}

fn commentary_title(written: &str) -> Result<CommentaryTitle, CommentaryError> {
    CommentaryTitle::new(written).map_err(|why| unreadable("the title", why))
}

impl State for CommentaryState {
    type Event = Event;
    type Kind = CommentaryKind;
    type Error = CommentaryError;

    /// How `event` changes this, as [`State::apply`] says.
    ///
    /// # Panics
    ///
    /// Never in practice: a slug made of a name is one that reading it back accepts.
    fn apply(&mut self, event: &Event) -> Result<(), CommentaryError> {
        // Read all of what an event says before any of it changes the commentary, so that
        // an event that cannot be applied leaves it as it was.
        match event {
            Event::CommentaryStarted(started) => {
                let tournament = TournamentId::from_str(&started.tournament_id)
                    .map_err(|why| unreadable("the tournament", why.code()))?;
                let title = commentary_title(&started.title)?;
                let slug = Slug::from_str(&started.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let writer = AccountId::from_str(&started.writer)
                    .map_err(|why| unreadable("the writer", why.code()))?;
                moment(&started.occurred_at)?;
                self.tournament = Some(tournament);
                self.title = Some(title);
                self.slug = Some(slug);
                self.writer = Some(writer);
            }
            Event::CommentaryTitleChanged(changed) => {
                let title = commentary_title(&changed.title)?;
                moment(&changed.occurred_at)?;
                self.title = Some(title);
            }
            Event::CommentaryCommentAdded(added) => {
                let id = comment_id(&added.comment_id)?;
                let text = comment_text(&added.text)?;
                let written_at = moment(&added.occurred_at)?;
                let comment = Comment {
                    id,
                    text,
                    written_at,
                    last_edited_at: None,
                };
                // Adding under an id the commentary has replaces that comment where it
                // stands, as the old site's map does, rather than adding another.
                match self.comments.iter_mut().find(|had| had.id == comment.id) {
                    Some(had) => *had = comment,
                    None => self.comments.push(comment),
                }
            }
            Event::CommentaryCommentEdited(edited) => {
                let edited_at = moment(&edited.occurred_at)?;
                // The old site names the comment by the words the event has it in, and
                // reads what it says only when it has the comment: an edit of one it does
                // not have is passed over unread, whatever it says.
                if let Some(had) = self
                    .comments
                    .iter_mut()
                    .find(|had| had.id.value() == edited.comment_id)
                {
                    had.text = comment_text(&edited.text)?;
                    had.last_edited_at = Some(edited_at);
                }
            }
            Event::CommentaryCommentDeleted(deleted) => {
                moment(&deleted.occurred_at)?;
                // Named by the words the event has it in, as an edit is: a comment that is
                // not one is taken out of nothing, and its words are kept as taken.
                self.comments
                    .retain(|had| had.id.value() != deleted.comment_id);
                if !self.deleted.contains(&deleted.comment_id) {
                    self.deleted.push(deleted.comment_id.clone());
                }
            }
            // The events of a commentary's stream are these five, and the old site passes
            // over any other without a word.
            _ => {}
        }
        Ok(())
    }
}

/// One writer's account of a tournament.
pub type Commentary = AggregateRoot<CommentaryState>;

impl Commentary {
    /// A new commentary `id` of `tournament` called `title`, written by `by` at `at`,
    /// which has no comments, found at the first slug of its title that none of the
    /// tournament's other commentaries has, nor the page that starts one.
    ///
    /// # Errors
    ///
    /// `Commentary.TitleTaken` when another has the title, however it is capitalised.
    ///
    /// # Panics
    ///
    /// Never in practice: a title is one a slug can be made of, `slugs_for` always has a last, and
    /// what is recorded is what a commentary can apply.
    pub fn start(
        id: CommentaryId,
        tournament: &TournamentId,
        title: &CommentaryTitle,
        taken: &CommentariesTaken,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<Self, CommentaryError> {
        refuse_a_title_taken(title, &taken.titles)?;
        let slug = Slug::from_name(title.as_str()).expect("a title is one a slug can be made of");
        let slugs: Vec<String> = std::iter::once(START_PAGE.to_owned())
            .chain(taken.slugs.iter().cloned())
            .collect();
        let slug = first_free(&slug, &id, &slugs);
        let mut commentary = Self::new(id, CommentaryState::default());
        commentary.record(Event::CommentaryStarted(CommentaryStarted {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            tournament_id: tournament.to_string(),
            title: title.to_string(),
            slug: slug.to_string(),
            writer: by.to_string(),
        }));
        Ok(commentary)
    }

    /// The commentary `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Commentary.Unreadable` where an event says something a commentary cannot be made
    /// from, and `Commentary.NotStarted` where the stream did not begin by starting it. A
    /// stream like either is refused whole, and not made into half of a commentary.
    ///
    /// # Panics
    ///
    /// Never in practice: see `apply`, on [`CommentaryState`].
    pub fn from_stream(id: CommentaryId, events: &[Event]) -> Result<Self, CommentaryError> {
        let commentary = Self::rebuilt_from(id, CommentaryState::default(), events)?;
        if commentary.state().writer.is_none() {
            return Err(CommentaryError::NotStarted);
        }
        Ok(commentary)
    }

    // Every commentary's stream begins by starting it, which `start` and `from_stream`
    // see to, so what the commentary was started with is always there.
    const STARTED: &'static str = "a commentary's stream begins by starting it";

    /// The account that started it, and the only one that may write in it.
    ///
    /// # Panics
    ///
    /// Never: a commentary is made by starting it, or rebuilt from a stream that did.
    #[must_use]
    pub fn writer(&self) -> &AccountId {
        self.state().writer.as_ref().expect(Self::STARTED)
    }

    /// The tournament it is a commentary on.
    ///
    /// # Panics
    ///
    /// Never: see `writer`.
    #[must_use]
    pub fn tournament(&self) -> &TournamentId {
        self.state().tournament.as_ref().expect(Self::STARTED)
    }

    /// What it is called.
    ///
    /// # Panics
    ///
    /// Never: see `writer`.
    #[must_use]
    pub fn title(&self) -> &CommentaryTitle {
        self.state().title.as_ref().expect(Self::STARTED)
    }

    /// Where it is found among its tournament's commentaries, made from its title when it
    /// was started and kept when the title is changed.
    ///
    /// # Panics
    ///
    /// Never: see `writer`.
    #[must_use]
    pub fn slug(&self) -> &Slug {
        self.state().slug.as_ref().expect(Self::STARTED)
    }

    /// Its comments not deleted, the first written first.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.state().comments
    }

    /// That the commentary is now called `title`, keeping its slug, so that every link to
    /// it still finds it. A title changed to what it is already records nothing.
    ///
    /// # Errors
    ///
    /// `Commentary.NotTheWriter` unless `by` is its writer, and `Commentary.TitleTaken`
    /// when another of the tournament's commentaries, of whose titles `others` are, has
    /// the title however it is capitalised.
    ///
    /// # Panics
    ///
    /// Never in practice: a commentary is made by starting it or rebuilt from a stream that did,
    /// and what is recorded is what a commentary can apply.
    pub fn change_title(
        &mut self,
        title: &CommentaryTitle,
        others: &[String],
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CommentaryError> {
        self.refuse_unless_writer(by)?;
        refuse_a_title_taken(title, others)?;
        if self.title() == title {
            return Ok(());
        }
        self.record(Event::CommentaryTitleChanged(CommentaryTitleChanged {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            title: title.to_string(),
        }));
        Ok(())
    }

    /// That `text` is added as the comment `id`, written at `at`.
    ///
    /// # Errors
    ///
    /// `Commentary.NotTheWriter` unless `by` is its writer, and
    /// `Commentary.CommentAlreadyAdded` when a comment, deleted or not, has the id.
    ///
    /// # Panics
    ///
    /// Never in practice: a commentary is made by starting it or rebuilt from a stream that did,
    /// and what is recorded is what a commentary can apply.
    pub fn add_comment(
        &mut self,
        id: &CommentId,
        text: &CommentText,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CommentaryError> {
        self.refuse_unless_writer(by)?;
        let state = self.state();
        if state.comments.iter().any(|had| had.id == *id)
            || state.deleted.iter().any(|gone| gone == id.value())
        {
            return Err(CommentaryError::CommentAlreadyAdded);
        }
        self.record(Event::CommentaryCommentAdded(CommentaryCommentAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            comment_id: id.to_string(),
            text: text.to_string(),
        }));
        Ok(())
    }

    /// That the comment `id` now says `text`, keeping its place and when it was written.
    /// An edit that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// `Commentary.NotTheWriter` unless `by` is its writer, and `Commentary.NoSuchComment`
    /// when it has no such comment, or has deleted it.
    ///
    /// # Panics
    ///
    /// Never in practice: a commentary is made by starting it or rebuilt from a stream that did,
    /// and what is recorded is what a commentary can apply.
    pub fn edit_comment(
        &mut self,
        id: &CommentId,
        text: &CommentText,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CommentaryError> {
        self.refuse_unless_writer(by)?;
        if self.comment_found(id)?.text == *text {
            return Ok(());
        }
        self.record(Event::CommentaryCommentEdited(CommentaryCommentEdited {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            comment_id: id.to_string(),
            text: text.to_string(),
        }));
        Ok(())
    }

    /// That the comment `id` is gone, for good.
    ///
    /// # Errors
    ///
    /// As editing it is refused: deleting one already deleted is refused as one never
    /// there.
    ///
    /// # Panics
    ///
    /// Never in practice: a commentary is made by starting it or rebuilt from a stream that did,
    /// and what is recorded is what a commentary can apply.
    pub fn delete_comment(
        &mut self,
        id: &CommentId,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), CommentaryError> {
        self.refuse_unless_writer(by)?;
        self.comment_found(id)?;
        self.record(Event::CommentaryCommentDeleted(CommentaryCommentDeleted {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            comment_id: id.to_string(),
        }));
        Ok(())
    }

    // Asked before anything else, so that somebody who may not write in it is told no
    // more than that, whatever they asked for.
    fn refuse_unless_writer(&self, by: &AccountId) -> Result<(), CommentaryError> {
        if self.writer() == by {
            Ok(())
        } else {
            Err(CommentaryError::NotTheWriter)
        }
    }

    fn comment_found(&self, id: &CommentId) -> Result<&Comment, CommentaryError> {
        self.state()
            .comments
            .iter()
            .find(|had| had.id == *id)
            .ok_or(CommentaryError::NoSuchComment)
    }
}
