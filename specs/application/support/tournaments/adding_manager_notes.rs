//! The steps of adding a manager note, over the world of the application's features about manager
//! notes: addings sent through the mediator the application's tournaments are stood up in, alone or
//! two at once. Included by the steps of adding a manager note.
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};
use futures::FutureExt as _;
use futures::future::BoxFuture;

use crate::accounts::{Accounts, code_of};

impl Accounts {
    /// Adds the manager note `title` to `tournament`, as the account written as `account`, and
    /// remembers it by its title where it is added.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics in sending the
    /// adding, as `Mediator::send` says.
    async fn add_a_manager_note(&mut self, account: &str, tournament: &str, title: &str) {
        let command = self.adding_of(account, tournament, title);
        let outcome = self.mediator().send(command).await;
        self.manager_notes.added = self.answered_or_refused(outcome);
        if let Some(id) = self.manager_notes.added.clone() {
            self.remember_manager_note(title, id);
        }
    }
}

/// Adds the manager note `title` to the tournament `name`, as the account at `address`, and looks
/// at the tournament.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, no part of the application has been stood up, or the mediator panics in
/// sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the manager note {string} to {string}"
)]
async fn adds(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world.tournaments.looking = Some(tournament.clone());
    world
        .add_a_manager_note(account.value(), tournament.value(), &title)
        .await;
}

/// Adds the manager note `title` to the tournament `name`, as the account the scenario took hold
/// of, and looks at the tournament.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, no part of the
/// application has been stood up, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(expr = "the reader signed in to that account adds the manager note {string} to {string}")]
async fn that_account_adds(world: &mut Accounts, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    world.tournaments.looking = Some(tournament.clone());
    world
        .add_a_manager_note(&account, tournament.value(), &title)
        .await;
}

/// Adds the manager note `title` to a tournament there is not, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no part of the
/// application has been stood up, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(
    expr = "the reader signed in to the account for {string} adds the manager note {string} to a tournament there is not"
)]
async fn adds_to_none(world: &mut Accounts, address: String, title: String) {
    let account = world.account_id_for(&address);
    let nobody = TournamentId::mint();
    world
        .add_a_manager_note(account.value(), nobody.value(), &title)
        .await;
}

/// Checks the last adding was answered with the id of the manager note `title` of the tournament
/// looked at.
///
/// # Panics
///
/// Where it was refused or answered with another id, the scenario looks at no tournament, the
/// application's tournaments are not stood up, or reading the notes fails.
#[then(expr = "it is answered with the id of the tournament's manager note {string}")]
async fn answered_with_the_id(world: &mut Accounts, title: String) {
    let answered = world
        .manager_notes
        .added
        .clone()
        .unwrap_or_else(|| panic!("It was refused: {:?}.", world.failure));
    let looking = world.tournament_looked_at();
    assert_eq!(answered, world.manager_note_in(&looking, &title).await);
}

// Two at once -------------------------------------------------------------------------------------

/// Asked for with another at once, each in a request of its own.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or no tournament
/// called `name` was created.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the reader signed in to the account for {string} is to add the manager note {string} to {string}"
)]
fn is_to_add(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = world.adding_of(account.value(), tournament.value(), &title);
    world.manager_notes.adding.push(command);
}

/// Each held just after it reads what it decides by, until the other has read it too, so that the
/// two are at once and not one done before the other begins. One that cannot read until the other
/// is done goes on alone after a moment, as it would had nothing held it.
///
/// # Panics
///
/// Where other than two addings are waiting, a lock on what holds them has been poisoned by a panic
/// while it was held, no part of the application has been stood up, or the mediator panics in
/// sending either, as `Mediator::send` says.
#[when(expr = "both notes are asked for at once")]
async fn both_at_once(world: &mut Accounts) {
    let adding = std::mem::take(&mut world.manager_notes.adding);
    assert_eq!(adding.len(), 2, "{} are waiting.", adding.len());
    *world.manager_notes.holding.lock().expect("the holding") =
        Some(std::sync::Arc::new(tokio::sync::Barrier::new(2)));
    let mediator = world.mediator();
    let asking: Vec<BoxFuture<'_, Result<(), Failure>>> = adding
        .into_iter()
        .map(|command| async move { mediator.send(command).await.map(|_| ()) }.boxed())
        .collect();
    let outcomes = futures::future::join_all(asking).await;
    *world.manager_notes.holding.lock().expect("the holding") = None;
    world.outcomes = outcomes
        .iter()
        .map(|outcome| outcome.as_ref().err().map(code_of))
        .collect();
}

/// Checks neither of the two asked for at once was refused.
///
/// # Panics
///
/// Where either was.
#[then(expr = "neither is refused")]
fn neither_is_refused(world: &mut Accounts) {
    assert_eq!(
        world.outcomes,
        vec![None, None],
        "They were answered {:?}.",
        world.outcomes
    );
}
