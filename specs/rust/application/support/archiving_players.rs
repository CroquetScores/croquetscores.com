// The steps of archiving a tournament's player, over the world of the application's features about
// accounts and tournaments: archivings sent through the mediator the application's tournaments are
// stood up in, of the player the scenario names in the tournament it looks at, and whether the
// player is archived and is in a competition, read back from where each is kept. Included by the
// steps of each feature that archives a tournament's player, or asks whether one is.
use croquetscores_application::operations::tournaments::archive_player::ArchivePlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn archive_the_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let player = self.player_asked_about(Some(name)).await;
        // Counted so that what archiving leaves recorded of a competition can be told from what
        // was there.
        if let Some(competition) = self.tournaments.competition_looking.clone() {
            self.tournaments.competition_events_before = self
                .tournaments_keeping()
                .stream_events(competition.value())
                .await
                .len();
        }
        let command = ArchivePlayer::new(account, &tournament, &player, Some(self.moment()))
            .expect("an archiving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    async fn player_is_archived(&self, name: &str) -> bool {
        let id = self.tournament_player_called(name).await;
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| *player.id() == id)
            .map(|player| player.archived())
            .expect("a player")
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has archived the player {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_player(account.value(), &name).await;
    assert_eq!(world.failure, None, "Archiving the player was refused.");
}

#[when(expr = "the reader signed in to the account for {string} archives the player {string}")]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_player(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account archives the player {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_player(&account, &name).await;
}

#[then(expr = "the tournament's player {string} is archived")]
async fn is_archived(world: &mut Accounts, name: String) {
    assert!(
        world.player_is_archived(&name).await,
        "{name} is not archived."
    );
}

#[then(expr = "the tournament's player {string} is not archived")]
async fn is_not_archived(world: &mut Accounts, name: String) {
    assert!(
        !world.player_is_archived(&name).await,
        "{name} is archived."
    );
}

#[then(expr = "the competition {string} does not have the player {string}")]
async fn does_not_have_the_player(world: &mut Accounts, competition: String, name: String) {
    let player = world.tournament_player_called(&name).await;
    assert!(
        world
            .competition_as_kept(&competition)
            .await
            .players()
            .iter()
            .all(|each| each.tournament_player() != &player),
        "{name} is in {competition}."
    );
}
