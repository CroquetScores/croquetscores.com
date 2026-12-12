//! The steps of starting a commentary, over the world of the application's features about
//! commentaries: startings sent through the mediator the application's tournaments are stood up in,
//! alone or two at once. Included by the steps of starting a commentary.
use croquetscores_application::failure::Failure;
use cucumber::{given, then, when};
use futures::FutureExt as _;
use futures::future::BoxFuture;

use crate::accounts::{Accounts, code_of};

impl Accounts {
    /// Sends the start of the commentary `title` on the tournament written as `tournament`, as the
    /// account written as `account` asks, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or a behaviour or the handler panics on
    /// the request, as `Mediator::send` says.
    async fn start_a_commentary(&mut self, account: &str, title: &str, tournament: &str) {
        let command = self.start_of(account, tournament, title);
        let outcome = self.mediator().send(command).await;
        self.commentaries.started = self.answered_or_refused(outcome);
    }

    /// The account the scenario took hold of.
    ///
    /// # Panics
    ///
    /// Where no account has been taken hold of.
    fn held_account(&self) -> String {
        self.confirmations
            .held
            .clone()
            .expect("No account has been taken hold of.")
    }
}

/// Starts the commentary `title` on the tournament `name`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or no tournament
/// called `name` was created; or where the start cannot be sent, as `start_a_commentary` says.
#[when(
    expr = "the reader signed in to the account for {string} starts the commentary {string} on {string}"
)]
async fn starts(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world.tournaments.looking = Some(tournament.clone());
    world
        .start_a_commentary(account.value(), &title, tournament.value())
        .await;
}

/// Starts the commentary `title` on the tournament `name`, as the account the scenario took hold
/// of.
///
/// # Panics
///
/// Where no account has been taken hold of, or no tournament called `name` was created; or where
/// the start cannot be sent, as `start_a_commentary` says.
#[when(expr = "the reader signed in to that account starts the commentary {string} on {string}")]
async fn that_account_starts(world: &mut Accounts, title: String, name: String) {
    let account = world.held_account();
    let tournament = world.tournament_named(&name);
    world.tournaments.looking = Some(tournament.clone());
    world
        .start_a_commentary(&account, &title, tournament.value())
        .await;
}

/// Starts a commentary with a title `length` characters long on the tournament `name`, as the
/// account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or no tournament
/// called `name` was created; or where the start cannot be sent, as `start_a_commentary` says.
#[when(
    expr = "the reader signed in to the account for {string} starts a commentary with a title of {int} characters on {string}"
)]
async fn starts_with_a_long_title(
    world: &mut Accounts,
    address: String,
    length: usize,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world.tournaments.looking = Some(tournament.clone());
    world
        .start_a_commentary(account.value(), &"a".repeat(length), tournament.value())
        .await;
}

/// Starts the commentary `title` on a tournament there is not, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the start cannot
/// be sent, as `start_a_commentary` says.
#[when(
    expr = "the reader signed in to the account for {string} starts the commentary {string} on a tournament there is not"
)]
async fn starts_on_none(world: &mut Accounts, address: String, title: String) {
    let account = world.account_id_for(&address);
    let nobody = croquetscores_domain::tournaments::tournament::TournamentId::mint();
    world
        .start_a_commentary(account.value(), &title, nobody.value())
        .await;
}

/// Checks the start was answered with the id of the commentary `title` of the tournament looked
/// at.
///
/// # Panics
///
/// Where the start was refused, or answered with another id; or where the scenario looks at no
/// tournament, nothing keeps commentaries, or reading its commentaries fails.
#[then(expr = "it is answered with the id of the tournament's commentary {string}")]
async fn answered_with_the_id(world: &mut Accounts, title: String) {
    let answered = world
        .commentaries
        .started
        .clone()
        .unwrap_or_else(|| panic!("It was refused: {:?}.", world.failure));
    let looking = world.tournament_looked_at();
    assert_eq!(answered, world.commentary_in(&looking, &title).await);
}

// Two at once -------------------------------------------------------------------------------------

// Asked for with another at once, each in a request of its own.
/// Makes ready the start of the commentary `title` on the tournament `name`, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or no tournament
/// called `name` was created.
#[given(
    expr = "the reader signed in to the account for {string} is to start the commentary {string} on {string}"
)]
fn is_to_start(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = world.start_of(account.value(), tournament.value(), &title);
    world.commentaries.starting.push(command);
}

// Each held just after it reads what it decides by, until the other has read it too, so that the
// two are at once and not one done before the other begins. One that cannot read until the other is
// done goes on alone after a moment, as it would had nothing held it.
/// Sends the two requests made ready, at once.
///
/// # Panics
///
/// Where other than two requests are waiting, or the lock on the holding is poisoned; or where no
/// part of the application has been stood up, or a behaviour or the handler panics on a request,
/// as `Mediator::send` says.
#[when(expr = "both are asked for at once")]
async fn both_at_once(world: &mut Accounts) {
    let starting = std::mem::take(&mut world.commentaries.starting);
    let changing = std::mem::take(&mut world.commentaries.changing);
    assert_eq!(
        starting.len() + changing.len(),
        2,
        "{} are waiting.",
        starting.len() + changing.len()
    );
    *world.commentaries.holding.lock().expect("the holding") =
        Some(std::sync::Arc::new(tokio::sync::Barrier::new(2)));
    let mediator = world.mediator();
    let mut asking: Vec<BoxFuture<'_, Result<(), Failure>>> = Vec::new();
    for command in starting {
        asking.push(async move { mediator.send(command).await.map(|_| ()) }.boxed());
    }
    for command in changing {
        asking.push(async move { mediator.send(command).await }.boxed());
    }
    let outcomes = futures::future::join_all(asking).await;
    *world.commentaries.holding.lock().expect("the holding") = None;
    world.outcomes = outcomes
        .iter()
        .map(|outcome| outcome.as_ref().err().map(code_of))
        .collect();
}

/// Checks one of the two requests sent at once was answered.
///
/// # Panics
///
/// Where none, or both, were answered.
#[then(expr = "one of them is answered")]
fn one_is_answered(world: &mut Accounts) {
    let answered = world
        .outcomes
        .iter()
        .filter(|outcome| outcome.is_none())
        .count();
    assert_eq!(answered, 1, "They were answered {:?}.", world.outcomes);
}
