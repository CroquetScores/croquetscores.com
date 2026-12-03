// The steps of archiving a player in a tournament's team, over the world of the application's
// features about accounts and tournaments: archivings sent through the mediator the application's
// tournaments are stood up in, of the player the scenario names, in the team it looks at, and
// whether the player is archived, and what was recorded of the test the scenario looks at, read
// back from where the tournament is kept. Included by the steps of each feature that archives a
// team's player, or asks whether one is.
use croquetscores_application::operations::tournaments::archive_team_player::ArchiveTeamPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn archive_the_team_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        // Counted so that what archiving leaves recorded of a test can be told from what was there.
        if let Some(competition) = self.tournaments.competition_looking.clone() {
            self.tournaments.competition_events_before = self
                .tournaments_keeping()
                .stream_events(competition.value())
                .await
                .len();
        }
        let command =
            ArchiveTeamPlayer::new(account, &tournament, &team, &player, Some(self.moment()))
                .expect("an archiving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has archived the team's player {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_team_player(account.value(), &name).await;
    assert_eq!(world.failure, None, "Archiving the player was refused.");
}

#[when(
    expr = "the reader signed in to the account for {string} archives the team's player {string}"
)]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_team_player(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account archives the team's player {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_team_player(&account, &name).await;
}

#[then(expr = "the team's player {string} is archived")]
async fn player_is_archived(world: &mut Accounts, name: String) {
    assert!(
        world.team_player_called(&name).await.archived(),
        "{name} is not archived."
    );
}

#[then(expr = "the team's player {string} is not archived")]
async fn player_is_not_archived(world: &mut Accounts, name: String) {
    assert!(
        !world.team_player_called(&name).await.archived(),
        "{name} is archived."
    );
}

#[then(expr = "nothing more is recorded of the competition")]
async fn nothing_more_of_the_competition(world: &mut Accounts) {
    let competition = world
        .tournaments
        .competition_looking
        .clone()
        .expect("The scenario looks at no competition.");
    let events = world
        .tournaments_keeping()
        .stream_events(competition.value())
        .await;
    assert_eq!(events.len(), world.tournaments.competition_events_before);
}
