//! The steps of restoring a tournament's archived team, over the world of the application's
//! features about accounts and tournaments: restorings sent through the mediator the application's
//! tournaments are stood up in, of the team the scenario names, in the tournament it asks about.
//! Whether the team is archived afterwards is read by archiving teams' steps, in
//! `support/tournaments/its_teams/archiving_teams.rs`. Included by the steps of each feature that
//! restores a team.
use croquetscores_application::operations::tournaments::its_teams::restore_team::RestoreTeam;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the restoring of the team `name`, as the account written as `account` asks, and keeps
    /// what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one; where it wrote no team and
    /// none of the tournaments it created has a team called `name`; or where no part of the
    /// application has been stood up, or a behaviour or the handler panics on the request, as
    /// `Mediator::send` says.
    async fn restore_the_team(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_asked_about(name).await;
        let command = RestoreTeam::new(account, &tournament, &team, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Restores the team `name` as the account registered at `address`.
///
/// # Panics
///
/// Where restoring the team is refused, or `address` is not an email address or no account was
/// registered at it; or where the restoring cannot be sent, as `restore_the_team` says.
#[given(expr = "{string} has restored the team {string}")]
async fn has_restored(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team(account.value(), &name).await;
    assert_eq!(world.failure, None, "Restoring the team was refused.");
}

/// Restores the team `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the restoring
/// cannot be sent, as `restore_the_team` says.
#[when(expr = "the reader signed in to the account for {string} restores the team {string}")]
async fn restores(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team(account.value(), &name).await;
}

/// Restores the team `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the restoring cannot be sent, as
/// `restore_the_team` says.
#[when(expr = "the reader signed in to that account restores the team {string}")]
async fn that_account_restores(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.restore_the_team(&account, &name).await;
}
