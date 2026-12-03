// The steps of archiving a tournament's competition, over the world of the application's features
// about accounts and tournaments: archivings sent through the mediator the application's
// tournaments are stood up in, of the competition the scenario names, in the tournament it asks
// about, and whether the competition is archived, read back from where the tournament is kept. The
// competition a request asks about is found as correcting one finds it, in
// support/updating_competitions.rs. Included by the steps of each feature that archives a
// competition, or asks whether one is, as restoring one does.
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetition;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn archive_the_competition(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(name).await;
        let command =
            ArchiveCompetition::new(account, &tournament, &competition, Some(self.moment()))
                .expect("an archiving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has archived the competition {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_competition(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Archiving the competition was refused."
    );
}

#[when(expr = "the reader signed in to the account for {string} archives the competition {string}")]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_competition(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account archives the competition {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_competition(&account, &name).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} archives the competition {string}"
)]
async fn the_account_written_as_archives(world: &mut Accounts, written: String, name: String) {
    world.archive_the_competition(&written, &name).await;
}

#[then(expr = "the tournament's competition {string} is archived")]
async fn is_archived(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.reference.archived());
}
