// The steps of restoring a tournament's archived team, over the world of the application's features
// about accounts and tournaments: restorings sent through the mediator the application's
// tournaments are stood up in, of the team the scenario names, in the tournament it asks about.
// Whether the team is archived afterwards is read by archiving teams' steps, in
// support/archiving_teams.rs. Included by the steps of each feature that restores a team.
use croquetscores_application::operations::tournaments::restore_team::RestoreTeam;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn restore_the_team(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_asked_about(name).await;
        let command = RestoreTeam::new(account, &tournament, &team, Some(self.moment()))
            .expect("a restoring");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has restored the team {string}")]
async fn has_restored(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team(account.value(), &name).await;
    assert_eq!(world.failure, None, "Restoring the team was refused.");
}

#[when(expr = "the reader signed in to the account for {string} restores the team {string}")]
async fn restores(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.restore_the_team(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account restores the team {string}")]
async fn that_account_restores(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.restore_the_team(&account, &name).await;
}
