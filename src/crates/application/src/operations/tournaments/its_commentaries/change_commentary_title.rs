//! Changing a commentary's title, by its writer. The commentary keeps its slug.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{CommentaryId, CommentaryState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::value_objects::commentary_title::CommentaryTitle;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, broken_by_commentary_title, tournament_for,
};
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::ports::events::event_store::EventStore;

/// Changing a commentary's title.
#[derive(Debug)]
pub struct ChangeCommentaryTitle {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The commentary, as its id is written.
    pub commentary: String,
    /// What the commentary is to be called, as it was typed.
    pub title: String,
}

impl ChangeCommentaryTitle {
    /// A changing of a commentary's title, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        commentary: impl Into<String>,
        title: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            commentary: commentary.into(),
            title: title.into(),
        }
    }
}

impl Command for ChangeCommentaryTitle {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a commentary's new title must be, asked on the way in.
#[derive(Debug, Default)]
pub struct ChangeCommentaryTitleValidator;

impl CommandValidator for ChangeCommentaryTitleValidator {
    type Command = ChangeCommentaryTitle;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_commentary_title` does, and it says why it does
    /// not.
    fn validate(&self, command: &ChangeCommentaryTitle) -> Vec<BrokenRule> {
        broken_by_commentary_title(&command.title)
    }
}

/// What changing a commentary's title is done by.
pub struct ChangeCommentaryTitleHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    commentaries: Arc<AggregateRepository<CommentaryState, E>>,
    listed: Arc<dyn TournamentCommentaries>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ChangeCommentaryTitleHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChangeCommentaryTitleHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ChangeCommentaryTitleHandler<E> {
    /// Changing the titles of the commentaries kept in `commentaries` on the tournaments kept in
    /// `tournaments`, as the accounts kept in `accounts` ask, told the titles the tournament's
    /// other commentaries have by `listed`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        commentaries: Arc<AggregateRepository<CommentaryState, E>>,
        listed: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            commentaries,
            listed,
        }
    }
}

/// Changing a commentary's title, in its own stream. Who may is the commentary's to say, since it
/// knows its writer, and whether commentary may be written on the tournament is the
/// tournament's, asked after, so that somebody who may not change it learns nothing of whether
/// the tournament is archived.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ChangeCommentaryTitleHandler<E> {
    type Command = ChangeCommentaryTitle;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Commentary::tournament`, `Commentary::change_title` or
    /// `CommentaryTitle::new` does, and each says why it does not.
    async fn handle(&self, command: &ChangeCommentaryTitle) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ChangeCommentaryTitle.NoSuchTournament",
        )
        .await?;
        let no_such_commentary = || -> Failure {
            Box::new(Refused::new(
                "ChangeCommentaryTitle.NoSuchCommentary",
                "There is no such commentary.",
            ))
        };
        let id = CommentaryId::from_str(&command.commentary).map_err(as_refusal)?;
        // Found under the tournament it is on, so that a commentary of another tournament is not
        // one this tournament has.
        let mut commentary = self
            .commentaries
            .load(&id)
            .await?
            .filter(|found| found.tournament() == tournament.id())
            .ok_or_else(no_such_commentary)?;
        let title = CommentaryTitle::new(&command.title).map_err(as_refusal)?;
        // The other commentaries' titles, from the read model of them.
        let others = self.listed.taken(tournament.id(), Some(&id)).await?.titles;
        commentary
            .change_title(
                &title,
                &others,
                by.account(),
                command.stamp().requested_at(),
            )
            .map_err(as_refusal)?;
        tournament.allow_writing_commentary().map_err(as_refusal)?;
        self.commentaries.save(&mut commentary).await
    }
}
