//! Starting a commentary on a tournament, written by the account that starts it. It is answered
//! with the new commentary's id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId, CommentaryState};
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

/// Starting a commentary on a tournament.
#[derive(Debug)]
pub struct StartCommentary {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// What the commentary is called, as it was typed.
    pub title: String,
}

impl StartCommentary {
    /// A starting of a commentary, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        title: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            title: title.into(),
        }
    }
}

impl Command for StartCommentary {
    type Answer = CommentaryId;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What a commentary to be started must carry, asked on the way in: a title.
#[derive(Debug, Default)]
pub struct StartCommentaryValidator;

impl CommandValidator for StartCommentaryValidator {
    type Command = StartCommentary;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `broken_by_commentary_title` does, and it says why it does
    /// not.
    fn validate(&self, command: &StartCommentary) -> Vec<BrokenRule> {
        broken_by_commentary_title(&command.title)
    }
}

/// What starting a commentary is done by.
pub struct StartCommentaryHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    commentaries: Arc<AggregateRepository<CommentaryState, E>>,
    listed: Arc<dyn TournamentCommentaries>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for StartCommentaryHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StartCommentaryHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> StartCommentaryHandler<E> {
    /// Starting commentaries kept in `commentaries` on the tournaments kept in `tournaments`, as
    /// the accounts kept in `accounts` ask, told what the tournament's others have taken by
    /// `listed`.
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

/// Starting a commentary on a tournament, by any account. The commentary is kept in a stream of
/// its own and the tournament records nothing of it, so anybody may write one, the tournament's
/// managers and strangers alike, as long as the tournament is not archived.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for StartCommentaryHandler<E> {
    type Command = StartCommentary;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Commentary::start` or `CommentaryTitle::new` does, and each says why
    /// it does not.
    async fn handle(&self, command: &StartCommentary) -> Result<CommentaryId, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "StartCommentary.NoSuchTournament",
        )
        .await?;
        tournament.allow_writing_commentary().map_err(as_refusal)?;
        let title = CommentaryTitle::new(&command.title).map_err(as_refusal)?;
        let id = CommentaryId::mint();
        // Told the titles and slugs the tournament's other commentaries have, a forgotten
        // writer's among them, by the read model of them.
        let taken = self.listed.taken(tournament.id(), None).await?;
        let mut commentary = Commentary::start(
            id.clone(),
            tournament.id(),
            &title,
            &taken,
            by.account(),
            command.stamp().requested_at(),
        )
        .map_err(as_refusal)?;
        self.commentaries.save(&mut commentary).await?;
        Ok(id)
    }
}
