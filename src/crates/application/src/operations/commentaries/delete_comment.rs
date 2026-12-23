//! Deleting a comment from a commentary, by its writer.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::commentaries::commentary_operations::commentary_asked_by;
use crate::ports::events::event_store::EventStore;

/// Deleting a comment from a commentary.
#[derive(Debug)]
pub struct DeleteComment {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The commentary, as its id is written.
    pub commentary: String,
    /// The comment, as its id is written.
    pub comment: String,
}

impl DeleteComment {
    /// A deleting of a comment, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        commentary: impl Into<String>,
        comment: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            commentary: commentary.into(),
            comment: comment.into(),
        }
    }
}

impl Command for DeleteComment {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What deleting a comment is done by.
pub struct DeleteCommentHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    commentaries: Arc<AggregateRepository<CommentaryState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for DeleteCommentHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteCommentHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> DeleteCommentHandler<E> {
    /// Deleting comments from the commentaries kept in `commentaries` on the tournaments kept in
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

/// Deleting a comment from a commentary, which only its writer may do. A comment the commentary does
/// not have, or has deleted, is the commentary's to refuse, as `Commentary.NoSuchComment`.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for DeleteCommentHandler<E> {
    type Command = DeleteComment;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Commentary::tournament` or `Commentary::delete_comment` does, and each
    /// says why it does not.
    async fn handle(&self, command: &DeleteComment) -> Result<(), Failure> {
        let (by, mut commentary) = commentary_asked_by(
            &self.tournaments,
            &self.accounts,
            &self.commentaries,
            &command.account,
            &command.tournament,
            &command.commentary,
            "DeleteComment.NoSuchCommentary",
        )
        .await?;
        let comment = CommentId::from_str(&command.comment).map_err(as_refusal)?;
        commentary
            .delete_comment(&comment, by.account(), command.stamp().requested_at())
            .map_err(as_refusal)?;
        self.commentaries.save(&mut commentary).await?;
        Ok(())
    }
}
