//! The steps of restoring a tournament's archived competition, over the world of the application's
//! features about accounts and tournaments: restorings sent through the mediator the application's
//! tournaments are stood up in, of the competition the scenario names, in the tournament it asks
//! about. The competition a request asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`, and whether it is archived afterwards is read
//! by archiving competitions' steps, in
//! `support/tournaments/its_competitions/archiving_competitions.rs`. Included by the steps of each
//! feature that restores a competition.
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetition;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the mediator, as `account`, a restoring of the competition `name` of the tournament
    /// asked about, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the tournament or the competition asked about cannot be found, as
    /// `tournament_asked_about` and `competition_to_update` say, no part of the application has
    /// been stood up, or sending the restoring through the mediator panics, as `Mediator::send`
    /// says.
    async fn restore_the_competition(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(name).await;
        let command = RestoreCompetition::new(account, &tournament, &competition, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Restores the competition `name` as the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// restoring through the mediator panics, as `Mediator::send` says; or where the restoring was
/// refused.
#[given(expr = "{string} has restored the competition {string}")]
async fn has_restored(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_competition(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Restoring the competition was refused."
    );
}

/// Restores the competition `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// restoring through the mediator panics, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} restores the competition {string}")]
async fn restores(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_competition(account.value(), &name).await;
}

/// Restores the competition `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the tournament or the competition asked about cannot
/// be found, as `tournament_asked_about` and `competition_to_update` say, no part of the
/// application has been stood up, or sending the restoring through the mediator panics, as
/// `Mediator::send` says.
#[when(expr = "the reader signed in to that account restores the competition {string}")]
async fn that_account_restores(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.restore_the_competition(&account, &name).await;
}

/// Restores the competition `name` as the account written as `written`.
///
/// # Panics
///
/// Where the tournament or the competition asked about cannot be found, as `tournament_asked_about`
/// and `competition_to_update` say, no part of the application has been stood up, or sending the
/// restoring through the mediator panics, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account written as {string} restores the competition {string}"
)]
async fn the_account_written_as_restores(world: &mut Accounts, written: String, name: String) {
    world.restore_the_competition(&written, &name).await;
}
