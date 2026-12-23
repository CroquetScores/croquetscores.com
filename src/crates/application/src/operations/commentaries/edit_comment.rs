//! Editing a comment in a commentary, by its writer.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::value_objects::comment_text::CommentText;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::commentaries::commentary_operations::commentary_asked_by;
use crate::operations::tournaments::itself::tournament_operations::broken_by_comment_text;
use crate::ports::events::event_store::EventStore;

/// Editing a comment in a commentary.
#[derive(Debug)]
pub struct EditComment {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The commentary, as its id is written.
    pub commentary: String,
    /// The comment, as its id is written.
    pub comment: String,
    /// What the comment is to say now, in Markdown, as it was typed.
    pub text: String,
}

impl EditComment {
    /// An editing of a comment, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        commentary: impl Into<String>,
        comment: impl Into<String>,
        text: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            commentary: commentary.into(),
            comment: comment.into(),
            text: text.into(),
        }
    }
}

impl Command for EditComment {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a comment's new text must say, asked on the way in.
#[derive(Debug, Default)]
pub struct EditCommentValidator;

impl CommandValidator for EditCommentValidator {
    type Command = EditComment;

    fn validate(&self, command: &EditComment) -> Vec<BrokenRule> {
        broken_by_comment_text(&command.text)
    }
}

/// What editing a comment is done by.
pub struct EditCommentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    commentaries: Arc<AggregateRepository<CommentaryState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for EditCommentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditCommentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> EditCommentHandler<E> {
    /// Editing comments in the commentaries kept in `commentaries` on the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        commentaries: Arc<AggregateRepository<CommentaryState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            commentaries,
        }
    }
}

/// Editing a comment in a commentary, which only its writer may do. A comment the commentary does
/// not have, or has deleted, is the commentary's to refuse, as `Commentary.NoSuchComment`.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for EditCommentHandler<E> {
    type Command = EditComment;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Commentary::tournament` or `Commentary::edit_comment` does, and each
    /// says why it does not.
    async fn handle(&self, command: &EditComment) -> Result<(), Failure> {
        let (by, mut commentary) = commentary_asked_by(
            &self.tournaments,
            &self.accounts,
            &self.commentaries,
            &command.account,
            &command.tournament,
            &command.commentary,
            "EditComment.NoSuchCommentary",
        )
        .await?;
        let comment = CommentId::from_str(&command.comment).map_err(as_refusal)?;
        let text = CommentText::new(&command.text).map_err(as_refusal)?;
        commentary
            .edit_comment(
                &comment,
                &text,
                by.account(),
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        self.commentaries.save(&mut commentary).await?;
        Ok(())
    }
}
