//! Editing a comment in a commentary, by its writer.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::value_objects::comment_text::CommentText;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::broken_rule::BrokenRule;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::command_validator::CommandValidator;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::operations::commentaries::commentary_operations::commentary_asked_by;
use crate::operations::tournaments::tournament_operations::broken_by_comment_text;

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
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing`, as every command is.
    pub fn new(
        account: &str,
        tournament: &str,
        commentary: &str,
        comment: &str,
        text: &str,
        requested_at: Option<ReadOnlyDate>,
    ) -> Result<Self, Refused> {
        Ok(Self {
            stamp: Stamp::new(requested_at, None)?,
            account: account.to_owned(),
            tournament: tournament.to_owned(),
            commentary: commentary.to_owned(),
            comment: comment.to_owned(),
            text: text.to_owned(),
        })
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
        let comment = CommentId::read(&command.comment).map_err(|failure| failure.code())?;
        let text = CommentText::from(&command.text).map_err(|broken| broken.code().as_str())?;
        commentary
            .edit_comment(
                &comment,
                &text,
                by.account(),
                command.stamp().requested_at(),
            )
            .map_err(|failure| failure.code())?;
        self.commentaries.save(&mut commentary).await?;
        Ok(())
    }
}
