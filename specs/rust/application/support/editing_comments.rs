//! The steps of editing a comment, over the world of the application's features about commentaries:
//! editings sent through the mediator the application's tournaments are stood up in, about the
//! comment the scenario names by what it said. Included by the steps of editing a comment.
use croquetscores_application::operations::commentaries::edit_comment::EditComment;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    /// Sends an editing of `comment` in `commentary` of `tournament` to say `text`, as `account`,
    /// at the scenario's moment, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics, as
    /// `Mediator::send` says.
    async fn edit_a_comment(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        commentary: &CommentaryId,
        comment: &CommentId,
        text: &str,
    ) {
        let command = EditComment::new(
            account,
            tournament.value(),
            commentary.value(),
            comment.value(),
            text,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        if self.answered_or_refused(outcome).is_some() {
            // Found afterwards by what it says now, and no longer by what it said.
            self.commentaries.comments.retain(|(_, id)| id != comment);
            self.remember_comment(text, comment.clone());
        }
    }
}

/// Edits the comment saying `text` in the commentary `title` of the tournament `name` to say
/// `to`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, the application's tournaments are not stood up, or the mediator panics on
/// the editing.
#[when(
    expr = "the reader signed in to the account for {string} edits the comment {string} in {string} of {string} to {string}"
)]
async fn edits(
    world: &mut Accounts,
    address: String,
    text: String,
    title: String,
    name: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    world
        .edit_a_comment(account.value(), &tournament, &commentary, &comment, &to)
        .await;
}

/// Edits the comment saying `text` in the commentary `title` of the tournament `name` to say
/// `to`, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, the
/// application's tournaments are not stood up, or the mediator panics on the editing.
#[when(
    expr = "the reader signed in to that account edits the comment {string} in {string} of {string} to {string}"
)]
async fn that_account_edits(
    world: &mut Accounts,
    text: String,
    title: String,
    name: String,
    to: String,
) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    world
        .edit_a_comment(&account, &tournament, &commentary, &comment, &to)
        .await;
}

/// Edits a comment never written, in the commentary `title` of the tournament `name`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, the application's tournaments are not stood up, or the mediator panics on
/// the editing.
#[when(
    expr = "the reader signed in to the account for {string} edits a comment in {string} of {string} there is not to {string}"
)]
async fn edits_one_there_is_not(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .edit_a_comment(
            account.value(),
            &tournament,
            &commentary,
            &CommentId::mint(),
            &to,
        )
        .await;
}

/// Edits a comment in a commentary the tournament `name` does not have.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or the mediator panics on the editing.
#[when(
    expr = "the reader signed in to the account for {string} edits a comment in a commentary of {string} there is not to {string}"
)]
async fn edits_in_a_commentary_there_is_not(
    world: &mut Accounts,
    address: String,
    name: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .edit_a_comment(
            account.value(),
            &tournament,
            &CommentaryId::mint(),
            &CommentId::mint(),
            &to,
        )
        .await;
}

/// Edits a comment in a commentary of a tournament never created.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the mediator
/// panics on the editing.
#[when(
    expr = "the reader signed in to the account for {string} edits a comment in a commentary of a tournament there is not to {string}"
)]
async fn edits_in_a_tournament_there_is_not(world: &mut Accounts, address: String, to: String) {
    let account = world.account_id_for(&address);
    world
        .edit_a_comment(
            account.value(),
            &TournamentId::mint(),
            &CommentaryId::mint(),
            &CommentId::mint(),
            &to,
        )
        .await;
}
