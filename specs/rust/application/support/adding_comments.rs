//! The steps of adding a comment, over the world of the application's features about commentaries:
//! addings sent through the mediator the application's tournaments are stood up in, about the
//! commentary the scenario names. Included by the steps of adding a comment.
use croquetscores_application::operations::commentaries::add_comment::AddComment;
use croquetscores_domain::tournaments::commentary::CommentaryId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Adds the comment `text` to `commentary` of `tournament`, as the account written as
    /// `account`, and remembers it by what it says where it is added.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics in sending the
    /// adding, as `Mediator::send` says.
    async fn add_a_comment(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        commentary: &CommentaryId,
        text: &str,
    ) {
        let command = AddComment::new(
            account,
            tournament.value(),
            commentary.value(),
            text,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.commentaries.commented = self.answered_or_refused(outcome);
        if let Some(id) = self.commentaries.commented.clone() {
            self.remember_comment(text, id);
        }
    }
}

/// Adds the comment `text` to the commentary `title` of `name`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the comment {string} to {string} of {string}"
)]
async fn adds(world: &mut Accounts, address: String, text: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .add_a_comment(account.value(), &tournament, &commentary, &text)
        .await;
}

/// Adds the comment `text` to the commentary `title` of `name`, as the account the scenario took
/// hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, its
/// commentaries cannot be read, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(
    expr = "the reader signed in to that account adds the comment {string} to {string} of {string}"
)]
async fn that_account_adds(world: &mut Accounts, text: String, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .add_a_comment(&account, &tournament, &commentary, &text)
        .await;
}

/// Adds a comment `length` characters long to the commentary `title` of `name`, as the account at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds a comment of {int} characters to {string} of {string}"
)]
async fn adds_a_long_one(
    world: &mut Accounts,
    address: String,
    length: usize,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .add_a_comment(
            account.value(),
            &tournament,
            &commentary,
            &"a".repeat(length),
        )
        .await;
}

/// Another tournament's commentary, by its id, asked to be written in as one of the tournament
/// named.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `of` or `asked_as` was created, the commentaries of `of` cannot be read, or the mediator panics
/// in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the comment {string} to {string} of {string} as a commentary of {string}"
)]
async fn adds_as_a_commentary_of(
    world: &mut Accounts,
    address: String,
    text: String,
    title: String,
    of: String,
    asked_as: String,
) {
    let account = world.account_id_for(&address);
    let commentary = world
        .commentary_in(&world.tournament_named(&of), &title)
        .await;
    let tournament = world.tournament_named(&asked_as);
    world
        .add_a_comment(account.value(), &tournament, &commentary, &text)
        .await;
}

/// Adds the comment `text` to a commentary `name` does not have, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or the mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the comment {string} to a commentary of {string} there is not"
)]
async fn adds_to_one_there_is_not(
    world: &mut Accounts,
    address: String,
    text: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .add_a_comment(account.value(), &tournament, &CommentaryId::mint(), &text)
        .await;
}

/// Adds the comment `text` to a commentary of a tournament there is not, as the account at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the mediator
/// panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the comment {string} to a commentary of a tournament there is not"
)]
async fn adds_to_a_tournament_there_is_not(world: &mut Accounts, address: String, text: String) {
    let account = world.account_id_for(&address);
    world
        .add_a_comment(
            account.value(),
            &TournamentId::mint(),
            &CommentaryId::mint(),
            &text,
        )
        .await;
}

/// Checks the last adding was answered with the id of the comment `text` in the commentary `title`
/// of `name`.
///
/// # Panics
///
/// Where it was refused or answered with another id, the commentary has no comment `text`, or the
/// commentary cannot be found, as `Accounts::commentary_called` says.
#[then(expr = "it is answered with the id of the comment {string} in {string} of {string}")]
async fn answered_with_the_id(world: &mut Accounts, text: String, title: String, name: String) {
    let answered = world
        .commentaries
        .commented
        .clone()
        .unwrap_or_else(|| panic!("It was refused: {:?}.", world.failure));
    let commentary = world.commentary_called(&title, &name).await;
    let found = commentary
        .comments()
        .iter()
        .find(|comment| comment.text.to_string() == text)
        .unwrap_or_else(|| panic!("It has no comment {text}."));
    assert_eq!(answered, found.id);
}
