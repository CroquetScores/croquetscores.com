//! Adding a comment to a commentary, by its writer. It is answered with the new comment's id.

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

/// Adding a comment to a commentary.
#[derive(Debug)]
pub struct AddComment {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The commentary, as its id is written.
    pub commentary: String,
    /// What the comment says, in Markdown, as it was typed.
    pub text: String,
}

impl AddComment {
    /// An adding of a comment, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        commentary: impl Into<String>,
        text: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            commentary: commentary.into(),
            text: text.into(),
        }
    }
}

impl Command for AddComment {
    type Answer = CommentId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a comment to be added must say, asked on the way in.
#[derive(Debug, Default)]
pub struct AddCommentValidator;

impl CommandValidator for AddCommentValidator {
    type Command = AddComment;

    fn validate(&self, command: &AddComment) -> Vec<BrokenRule> {
        broken_by_comment_text(&command.text)
    }
}

/// What adding a comment is done by.
pub struct AddCommentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    commentaries: Arc<AggregateRepository<CommentaryState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddCommentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddCommentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddCommentHandler<E> {
    /// Adding comments to the commentaries kept in `commentaries` on the tournaments kept in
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

/// Adding a comment to a commentary, which only its writer may do. It is answered with the new
/// comment's id.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddCommentHandler<E> {
    type Command = AddComment;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Commentary::tournament` or `Commentary::add_comment` does, and each
    /// says why it does not.
    async fn handle(&self, command: &AddComment) -> Result<CommentId, Failure> {
        let (by, mut commentary) = commentary_asked_by(
            &self.tournaments,
            &self.accounts,
            &self.commentaries,
            &command.account,
            &command.tournament,
            &command.commentary,
            "AddComment.NoSuchCommentary",
        )
        .await?;
        let id = CommentId::mint();
        let text = CommentText::new(&command.text).map_err(as_refusal)?;
        commentary
            .add_comment(&id, &text, by.account(), command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.commentaries.save(&mut commentary).await?;
        Ok(id)
    }
}
