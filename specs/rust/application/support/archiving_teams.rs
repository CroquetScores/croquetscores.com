// The steps of archiving a tournament's team, over the world of the application's features about
// accounts and tournaments: archivings sent through the mediator the application's tournaments are
// stood up in, of the team the scenario names, in the tournament it asks about, and whether the
// team is archived, read back from where the tournament is kept. Included by the steps of each
// feature that archives a team, or asks whether one is, as restoring one does.
use croquetscores_application::operations::tournaments::archive_team::ArchiveTeam;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn archive_the_team(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_asked_about(name).await;
        let command = ArchiveTeam::new(account, &tournament, &team, Some(self.moment()))
            .expect("an archiving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    async fn is_archived(&self, name: &str) -> bool {
        self.team_called(name)
            .await
            .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
            .archived()
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has archived the team {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_team(account.value(), &name).await;
    assert_eq!(world.failure, None, "Archiving the team was refused.");
}

#[when(expr = "the reader signed in to the account for {string} archives the team {string}")]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_team(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account archives the team {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_team(&account, &name).await;
}

#[then(expr = "the team {string} is archived")]
async fn team_is_archived(world: &mut Accounts, name: String) {
    assert!(world.is_archived(&name).await, "{name} is not archived.");
}

#[then(expr = "the team {string} is not archived")]
async fn team_is_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.is_archived(&name).await, "{name} is archived.");
}
